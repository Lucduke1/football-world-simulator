//! Le monde vivant : progression du temps jour par jour, matchs, économie, IA, fin de saison.

use crate::engine::{self, Side};
use crate::generate::{self, InitClub, InitPlayer};
use crate::model::*;
use crate::params;
use crate::schedule::{double_round_robin, season_dates, weekday};
use fws_core::WorldDay;
use fws_rng::WorldSeed;
use fws_rules::comparative::ComparativeStats;
use fws_rules::season::{next_season, playoff_ties, SeasonInput};
use fws_rules::Pyramid;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingDecision {
    pub kind: String,
    pub title: String,
    pub role: String,
    pub day: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Outbox {
    pub results: Vec<(Fixture, MatchResult)>,
    pub news: Vec<News>,
    pub ledger: Vec<LedgerEntry>,
    pub transfers: Vec<Transfer>,
    pub archives: Vec<SeasonArchive>,
    pub seasons: Vec<SeasonLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct World {
    pub seed: u64,
    pub season: i32,
    pub day: i64,
    pub pyramid: Pyramid,
    pub clubs: Vec<Club>,
    pub players: Vec<Player>,
    pub fixtures: Vec<Fixture>,
    pub next_fixture: u32,
    pub cup_alive: Vec<ClubIdx>,
    pub cup_round: u8,
    pub pending: Vec<PendingDecision>,
    /// Mouvements proposés en fin de saison, en attente de validation MFA.
    pub proposed: Option<Vec<fws_rules::season::Movement>>,
    pub loans: Vec<(PlayerIdx, ClubIdx, ClubIdx)>,
    #[serde(skip)]
    pub outbox: Outbox,
    /// Effectifs par club, valables pendant les matchs d'une journée seulement (aucun mouvement de joueur) ; vide sinon.
    #[serde(skip)]
    roster: Vec<Vec<PlayerIdx>>,
    pub notes: Vec<String>,
    #[serde(default)]
    pub investigations: Vec<crate::mfa::Investigation>,
    #[serde(default)]
    pub ceremony: Option<crate::awards::Ceremony>,
    #[serde(default)]
    pub award_history: Vec<crate::awards::AwardRecord>,
    #[serde(default)]
    pub deals: Vec<crate::deals::Deal>,
    #[serde(default)]
    pub mails: Vec<crate::deals::Mail>,
    /// Joueurs de vos clubs sur la liste des transferts, avec leur prix demandé.
    #[serde(default)]
    pub listed: Vec<(PlayerIdx, i64)>,
    /// Pourcentages à la revente : (joueur, ancien club, %).
    #[serde(default)]
    pub sell_ons: Vec<(PlayerIdx, ClubIdx, u8)>,
    #[serde(default)]
    pub next_deal: u32,
    #[serde(default)]
    pub next_mail: u32,
    #[serde(default)]
    pub injury_seen: BTreeMap<PlayerIdx, i64>,
    #[serde(default)]
    pub euro_quotas: Vec<(String, u8)>,
    #[serde(default)]
    pub euro: Vec<crate::euro::EuroCup>,
    /// Engagés de Miréva pour la saison suivante (LDC, EL, ECL), fixés en fin de saison.
    #[serde(default)]
    pub euro_next: Vec<Vec<ClubIdx>>,
    /// V0.12 : liste des prêts, entraîneurs, plans de remboursement, SuperCoupe de l'UEFA, Ballon d'Or mondial.
    #[serde(default)]
    pub loan_listed: Vec<PlayerIdx>,
    #[serde(default)]
    pub free_coaches: Vec<crate::club_life::CoachOffer>,
    #[serde(default)]
    pub interim: Vec<ClubIdx>,
    #[serde(default)]
    pub debt_plans: Vec<crate::club_life::DebtPlan>,
    #[serde(default)]
    pub uefa_next: Option<(ClubIdx, ClubIdx)>,
    #[serde(default)]
    pub uefa_supercup: Vec<(i32, String, String, String)>,
    #[serde(default)]
    pub ballon: Vec<crate::club_life::BallonYear>,
    /// Dernier réglage d'équilibrage appliqué à la partie (V0.13).
    #[serde(default)]
    pub tuning: u8,
    /// Version des données (0 = partie antérieure à la V0.10).
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub mandates: Vec<crate::mandates::Mandate>,
    #[serde(default)]
    pub cases: Vec<crate::cases::Case>,
    /// Confiance envers la MFA (0–100) ; 70 = neutre. Agit sur les droits télévisés.
    #[serde(default = "seventy")]
    pub mfa_trust: u8,
    #[serde(default)]
    pub nations: Vec<crate::intl::Nation>,
    #[serde(default)]
    pub intl: Vec<crate::intl::IntlComp>,
    #[serde(default)]
    pub intl_history: Vec<crate::intl::IntlRecord>,
    /// Buteurs par compétition de la saison : (compétition, joueur, buts).
    #[serde(default)]
    pub comp_goals: Vec<(String, PlayerIdx, u16)>,
    /// SuperCoupe de la saison : (vainqueur, battu, score).
    #[serde(default)]
    pub supercup: Option<(ClubIdx, ClubIdx, String)>,
}

fn seventy() -> u8 {
    70
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AdvanceReport {
    pub days: u32,
    pub matches: u32,
    pub stopped: String,
    pub date: String,
}

impl World {
    /// Saison (année de début) à laquelle appartient un jour.
    pub fn season_of(&self, day: i64) -> i32 {
        let c = WorldDay(day).to_civil();
        if c.month >= 7 {
            c.year
        } else {
            c.year - 1
        }
    }
    pub fn date(&self) -> String {
        WorldDay(self.day).to_civil().to_string()
    }
    pub fn level(&self, c: ClubIdx) -> u8 {
        self.pyramid
            .division(&self.clubs[c].division)
            .map(|d| d.level)
            .unwrap_or(if self.clubs[c].country != "MIR" { 1 } else { 9 })
    }

    /// GEN plancher pour compléter un effectif (fourchette du club étranger ou du niveau).
    pub fn gen_floor(&self, c: ClubIdx) -> i32 {
        match self.clubs[c].gen_range {
            Some((lo, _)) => lo as i32,
            None => params::generated_level_gen(self.level(c)),
        }
    }
    pub fn division_name(&self, id: &str) -> String {
        self.pyramid
            .division(id)
            .map(|d| d.name.clone())
            .unwrap_or_else(|| id.into())
    }
    pub fn squad(&self, c: ClubIdx) -> Vec<PlayerIdx> {
        if self.clubs[c].kind == KIND_NATION {
            return self.nation_of(c).map(|n| self.nations[n].callups.clone()).unwrap_or_default();
        }
        if let Some(r) = self.roster.get(c) {
            return r.clone();
        }
        (0..self.players.len())
            .filter(|&p| self.players[p].club == Some(c) && !self.players[p].retired && self.players[p].team == 0)
            .collect()
    }

    /// Effectifs de tous les clubs en un seul parcours (sélections : liste vide). Même contenu et même ordre que `squad`.
    pub fn squads(&self) -> Vec<Vec<PlayerIdx>> {
        let mut v = vec![vec![]; self.clubs.len()];
        for (i, p) in self.players.iter().enumerate() {
            if let (Some(c), false, 0) = (p.club, p.retired, p.team) {
                v[c].push(i);
            }
        }
        v
    }

    pub fn new(seed: u64, pyramid: Pyramid, clubs: &[InitClub], players: &[InitPlayer]) -> World {
        World::new_with(seed, pyramid, clubs, players, false)
    }

    /// Nouvelle partie ; `kings` active la base de la King's League fournie par l'utilisateur.
    pub fn new_with(seed: u64, pyramid: Pyramid, clubs: &[InitClub], players: &[InitPlayer], kings: bool) -> World {
        let (kc, kp) = if kings { crate::kings::prepare(clubs, players) } else { (clubs.to_vec(), players.to_vec()) };
        let mut b = generate::build(seed, &pyramid, &kc, &kp, 2027, kings);
        crate::world_base::add_to(&mut b.clubs, &mut b.players, 2027);
        let mut notes = vec![];
        if b.unattached_official > 0 {
            notes.push(format!("{} joueur(s) fourni(s) sans club de Miréva : non placés (aucun rattachement inventé).", b.unattached_official));
        }
        if !b.missing_controlled.is_empty() {
            notes.push(format!(
                "Clubs contrôlables introuvables : {}.",
                b.missing_controlled.join(", ")
            ));
        }
        let mut w = World {
            seed,
            season: 2027,
            day: 0,
            pyramid,
            clubs: b.clubs,
            players: b.players,
            fixtures: vec![],
            next_fixture: 1,
            cup_alive: vec![],
            cup_round: 0,
            pending: vec![],
            proposed: None,
            loans: vec![],
            outbox: Outbox::default(),
            roster: vec![],
            notes,
            investigations: vec![],
            ceremony: None,
            award_history: vec![],
            deals: vec![],
            mails: vec![],
            listed: vec![],
            sell_ons: vec![],
            next_deal: 1,
            next_mail: 1,
            injury_seen: BTreeMap::new(),
            euro_quotas: vec![],
            euro: vec![],
            euro_next: vec![],
            loan_listed: vec![],
            free_coaches: vec![],
            interim: vec![],
            debt_plans: vec![],
            uefa_next: None,
            uefa_supercup: vec![],
            ballon: vec![],
            tuning: 0,
            version: 1,
            mandates: vec![],
            cases: vec![],
            mfa_trust: 70,
            nations: vec![],
            intl: vec![],
            intl_history: vec![],
            comp_goals: vec![],
            supercup: None,
        };
        w.init_academies();
        w.upgrade();
        if kings {
            w.kings_honours();
        }
        // Solde de départ inscrit au journal, pour que la somme du journal égale toujours le solde (§108).
        for c in (0..w.clubs.len()).filter(|&c| w.clubs[c].country == "MIR").collect::<Vec<_>>() {
            let start = std::mem::take(&mut w.clubs[c].balance);
            w.pay(
                c,
                start,
                "solde_initial",
                "Solde au 1er juillet 2027 (provisoire)",
            );
        }
        w.schedule_season();
        w.news(
            "Institutions",
            "Ouverture de la saison 2027-2028",
            &format!(
                "{} clubs répartis en {} groupes entament la saison.",
                w.clubs.iter().filter(|c| c.country == "MIR").count(),
                w.pyramid.total_groups()
            ),
        );
        w
    }

    pub(crate) fn news(&mut self, cat: &str, title: &str, body: &str) {
        self.outbox.news.push(News {
            day: self.day,
            category: cat.into(),
            title: title.into(),
            body: body.into(),
        });
    }

    pub(crate) fn pay(&mut self, club: ClubIdx, amount: i64, kind: &str, label: &str) {
        // Aucun centime dans le jeu : toute opération est arrondie à l'euro le plus proche.
        let amount = round_eur(amount);
        if self.clubs[club].country != "MIR" {
            // Clubs étrangers : seuls les transferts et les primes européennes sont suivis, sans journal.
            if self.clubs[club].kind == 0 && matches!(kind, "transferts" | "primes_europe") {
                self.clubs[club].balance += amount;
            }
            return;
        }
        if amount == 0 {
            return;
        }
        self.clubs[club].balance += amount;
        self.outbox.ledger.push(LedgerEntry {
            day: self.day,
            club,
            amount,
            kind: kind.into(),
            label: label.into(),
        });
    }

    pub(crate) fn add_fixture(
        &mut self,
        day: i64,
        comp: Competition,
        home: ClubIdx,
        away: ClubIdx,
        tie_with: Option<u32>,
    ) -> u32 {
        let id = self.next_fixture;
        self.next_fixture += 1;
        self.fixtures.push(Fixture {
            id,
            day,
            comp,
            home,
            away,
            result: None,
            tie_with,
        });
        id
    }

    pub fn schedule_season(&mut self) {
        self.fixtures.clear();
        let dates = season_dates(self.season);
        let groups: Vec<(String, String)> = self
            .pyramid
            .divisions
            .iter()
            .flat_map(|d| {
                d.groups
                    .iter()
                    .map(move |g| (d.id.clone(), g.letter.clone()))
            })
            .collect();
        for (div, g) in groups {
            let mut members: Vec<ClubIdx> = (0..self.clubs.len())
                .filter(|&c| self.clubs[c].division == div && self.clubs[c].group == g)
                .collect();
            members.sort_by(|a, b| self.clubs[*a].uid.cmp(&self.clubs[*b].uid));
            WorldSeed(self.seed)
                .stream(&format!("schedule/{}/{div}/{g}", self.season))
                .shuffle(&mut members);
            for (r, round) in double_round_robin(members.len()).into_iter().enumerate() {
                for (h, a) in round {
                    self.add_fixture(
                        dates.league_days[r],
                        Competition::League {
                            division: div.clone(),
                            group: g.clone(),
                            round: r as u16 + 1,
                        },
                        members[h],
                        members[a],
                        None,
                    );
                }
            }
        }
        self.cup_alive = (0..self.clubs.len()).filter(|&c| self.clubs[c].country == "MIR").collect();
        self.cup_round = 0;
        self.supercup = None;
        self.comp_goals.clear();
        self.euro_setup();
        self.intl_setup();
        self.schedule_uefa_supercup();
    }

    /// Tirage du tour suivant de la coupe (512 clubs : 8 tours aller-retour + finale, D-36).
    fn draw_cup(&mut self) {
        let dates = season_dates(self.season);
        self.cup_round += 1;
        let mut pool = self.cup_alive.clone();
        WorldSeed(self.seed)
            .stream(&format!("cup/{}/{}", self.season, self.cup_round))
            .shuffle(&mut pool);
        if self.cup_round == 9 {
            if pool.len() == 2 {
                self.add_fixture(
                    dates.cup_final,
                    Competition::Cup { round: 9, leg: 1 },
                    pool[0],
                    pool[1],
                    None,
                );
                let (a, b) = (
                    self.clubs[pool[0]].name.clone(),
                    self.clubs[pool[1]].name.clone(),
                );
                self.news(
                    "Compétitions",
                    "Finale de la Coupe de Miréva",
                    &format!("{a} et {b} se retrouveront au stade national."),
                );
            }
            return;
        }
        let r = self.cup_round as usize;
        let (d1, d2) = (dates.cup_legs[2 * (r - 1)], dates.cup_legs[2 * (r - 1) + 1]);
        for pair in pool.chunks(2) {
            if pair.len() < 2 {
                continue;
            }
            let first = self.add_fixture(
                d1,
                Competition::Cup {
                    round: r as u8,
                    leg: 1,
                },
                pair[0],
                pair[1],
                None,
            );
            let second = self.add_fixture(
                d2,
                Competition::Cup {
                    round: r as u8,
                    leg: 2,
                },
                pair[1],
                pair[0],
                Some(first),
            );
            if let Some(f) = self.fixtures.iter_mut().find(|f| f.id == first) {
                f.tie_with = Some(second);
            }
        }
        self.news(
            "Compétitions",
            &format!("Coupe de Miréva : tirage du tour {r}"),
            &format!("{} clubs encore en lice.", pool.len()),
        );
    }

    // ---------- Classements ----------

    pub fn standings(&self, div: &str, group: &str) -> Vec<StandingRow> {
        let mut rows: BTreeMap<ClubIdx, StandingRow> = (0..self.clubs.len())
            .filter(|&c| self.clubs[c].division == div && self.clubs[c].group == group)
            .map(|c| {
                (
                    c,
                    StandingRow {
                        club: c,
                        points: -self.clubs[c].points_penalty,
                        ..Default::default()
                    },
                )
            })
            .collect();
        for f in &self.fixtures {
            let Competition::League {
                division, group: g, ..
            } = &f.comp
            else {
                continue;
            };
            if division != div || g != group {
                continue;
            }
            let Some(r) = &f.result else { continue };
            for (c, gf, ga) in [(f.home, r.hg, r.ag), (f.away, r.ag, r.hg)] {
                let Some(row) = rows.get_mut(&c) else {
                    continue;
                };
                row.played += 1;
                row.gf += gf as u16;
                row.ga += ga as u16;
                match gf.cmp(&ga) {
                    std::cmp::Ordering::Greater => {
                        row.won += 1;
                        row.points += 3
                    }
                    std::cmp::Ordering::Equal => {
                        row.drawn += 1;
                        row.points += 1
                    }
                    std::cmp::Ordering::Less => row.lost += 1,
                }
            }
            for e in &r.events {
                let c = if e.home_side { f.home } else { f.away };
                if let Some(row) = rows.get_mut(&c) {
                    row.fair_play += match e.kind.as_str() {
                        "yellow" => 1,
                        "red" => 3,
                        _ => 0,
                    };
                }
            }
        }
        let mut v: Vec<StandingRow> = rows.into_values().collect();
        // Départage PROVISOIRE (D-02 non tranchée) : points, différence de buts, buts marqués, fair-play, nom.
        v.sort_by(|a, b| {
            (b.points, b.gf as i32 - b.ga as i32, b.gf, -b.fair_play)
                .cmp(&(a.points, a.gf as i32 - a.ga as i32, a.gf, -a.fair_play))
                .then_with(|| self.clubs[a.club].name.cmp(&self.clubs[b.club].name))
        });
        v
    }

    // ---------- Temps ----------

    /// Avance jusqu'au jour `target` inclus, au plus une saison (§10), arrêt sur décision obligatoire
    /// ou sur interruption demandée.
    pub fn advance_to(&mut self, target: i64, cancel: &AtomicBool) -> AdvanceReport {
        let limit = season_dates(self.season).end;
        let target = target.min(limit).max(self.day);
        let mut rep = AdvanceReport::default();
        while self.day < target {
            if !self.pending.is_empty() {
                rep.stopped = format!("Décision obligatoire : {}", self.pending[0].title);
                break;
            }
            if cancel.load(Ordering::Relaxed) {
                rep.stopped = "Interrompu à votre demande".into();
                break;
            }
            self.day += 1;
            rep.days += 1;
            rep.matches += self.process_day();
        }
        if rep.stopped.is_empty() {
            rep.stopped = if !self.pending.is_empty() {
                format!("Décision obligatoire : {}", self.pending[0].title)
            } else {
                "Date atteinte".into()
            };
        }
        rep.date = self.date();
        rep
    }

    fn process_day(&mut self) -> u32 {
        let d = self.day;
        let dates = season_dates(self.season);
        let civ = WorldDay(d).to_civil();
        // Récupération quotidienne.
        for p in self.players.iter_mut() {
            p.fatigue = p.fatigue.saturating_sub(6);
        }
        if weekday(d) == 0 {
            self.weekly_wages();
            let window = matches!(civ.month, 7 | 8) || civ.month == 1;
            if window {
                self.ai_transfers();
            }
        }
        if civ.day == 1 {
            self.monthly_income();
        }
        let todays: Vec<usize> = (0..self.fixtures.len())
            .filter(|&i| self.fixtures[i].day == d && self.fixtures[i].result.is_none())
            .collect();
        let n = todays.len() as u32;
        for &i in &todays {
            if matches!(self.fixtures[i].comp, Competition::Intl { .. }) {
                self.ready_nation(self.fixtures[i].home);
                self.ready_nation(self.fixtures[i].away);
            }
        }
        if !todays.is_empty() {
            self.roster = self.squads();
        }
        for i in todays {
            self.play_fixture(i);
        }
        self.roster = vec![];
        // Les barrages sont fixés dès la dernière journée de championnat jouée.
        if d == dates.league_days[37] && !self.fixtures.iter().any(|f| matches!(f.comp, Competition::Playoff { .. })) {
            self.schedule_playoffs();
        }
        self.euro_tick();
        if d == dates.super_cup - 4 {
            self.schedule_supercup();
        }
        self.intl_tick();
        self.deals_tick();
        self.loans_tick();
        self.cases_tick();
        if weekday(d) == 5 && !matches!(civ.month, 6 | 7) {
            self.youth_matchday();
        }
        // Tirages de coupe : le soir du dernier match du tour précédent.
        let next_round = self.cup_round as usize + 1;
        if next_round <= 8
            && self.cup_alive.len() > 2
            && dates.cup_legs[2 * (next_round - 1)] - 7 == d
            && self.cup_round_complete()
        {
            self.draw_cup();
        }
        if next_round == 9 && self.cup_alive.len() == 2 && dates.cup_final - 14 == d {
            self.draw_cup();
        }
        if d == dates.end {
            self.end_season();
            self.mfa_autopilot();
        }
        n
    }

    fn cup_round_complete(&self) -> bool {
        self.fixtures
            .iter()
            .filter(|f| matches!(f.comp, Competition::Cup { round, .. } if round == self.cup_round))
            .all(|f| f.result.is_some())
    }

    fn weekly_wages(&mut self) {
        let mut per: BTreeMap<ClubIdx, i64> = BTreeMap::new();
        for p in &self.players {
            if let (Some(c), false) = (p.club, p.retired) {
                *per.entry(c).or_default() += p.wage;
            }
        }
        for (c, w) in per {
            self.pay(c, -w, "salaires", "Salaires de la semaine");
        }
    }

    fn monthly_income(&mut self) {
        for c in 0..self.clubs.len() {
            let lvl = self.level(c);
            self.pay(
                c,
                // La confiance envers la MFA fait varier les droits de 14 % à la baisse à 6 % à la hausse.
                params::tv_monthly(lvl) * (430 + self.mfa_trust as i64) / 500,
                "droits_tv",
                "Droits télévisuels du mois",
            );
            let sponsor = params::tv_monthly(lvl) * self.clubs[c].reputation as i64 / 150;
            self.pay(c, sponsor, "sponsors", "Partenariats du mois");
            let merch = params::tv_monthly(lvl) * self.clubs[c].reputation as i64 / 400;
            self.pay(c, merch, "merchandising", "Ventes de produits dérivés");
            if self.clubs[c].country == "MIR" {
                let subs = self.clubs[c].capacity as i64 * params::ticket_price(lvl) * 3 / 10;
                self.pay(c, subs, "abonnements", "Abonnements du mois");
                self.pay(c, -(params::tv_monthly(lvl) * 6 / 100), "staff", "Salaires du staff et de l'encadrement");
                self.pay(c, -(params::tv_monthly(lvl) * 4 / 100), "infrastructures", "Entretien du stade et du centre");
            }
        }
        self.debts_monthly();
    }

    fn play_fixture(&mut self, i: usize) {
        let f = self.fixtures[i].clone();
        let mut rng = WorldSeed(self.seed).stream(&format!("match/{}/{}", self.season, f.id));
        let (hr, ar) = (self.match_lineup(f.home, f.away, &f), self.match_lineup(f.away, f.home, &f));
        let (hx, hb, ax, ab) = (hr.xi.clone(), hr.bench.clone(), ar.xi.clone(), ar.bench.clone());
        let (knockout, agg) = match &f.comp {
            Competition::Cup { leg: 2, .. } | Competition::Playoff { leg: 2, .. } => {
                let first = f
                    .tie_with
                    .and_then(|t| self.fixtures.iter().find(|x| x.id == t))
                    .and_then(|x| x.result.as_ref().map(|r| (r.ag, r.hg)));
                (true, first)
            }
            Competition::Cup { round: 9, .. } | Competition::Euro { stage: 5, .. } | Competition::SuperCup | Competition::UefaSuperCup | Competition::Intl { ko: true, .. } => (true, None),
            Competition::Euro { stage, leg: 2, .. } if *stage > 0 => {
                let first = f
                    .tie_with
                    .and_then(|t| self.fixtures.iter().find(|x| x.id == t))
                    .and_then(|x| x.result.as_ref().map(|r| (r.ag, r.hg)));
                (true, first)
            }
            _ => (false, None),
        };
        let intl = matches!(f.comp, Competition::Intl { .. });
        let neutral = match &f.comp {
            Competition::Cup { round: 9, .. } | Competition::Euro { stage: 5, .. } | Competition::SuperCup | Competition::UefaSuperCup => true,
            Competition::Intl { key, .. } => matches!(key.as_str(), "euro" | "cdm" | "copa" | "can") || (key == "ldn" && f.day >= season_dates(self.season).intl_final),
            _ => false,
        };
        let out = {
            let home = Side {
                lineup: hx.clone(),
                bench: hb,
                players: &self.players,
                coach_quality: self.clubs[f.home].coach.quality,
                home: !neutral,
                mods: crate::tactics::get(&hr.formation).mods,
                slots: hr.slots.clone(),
                captain: hr.captain,
                penalty_taker: hr.penalty,
                fk_taker: hr.free_kick,
                corner_taker: hr.corner,
            };
            let away = Side {
                lineup: ax.clone(),
                bench: ab,
                players: &self.players,
                coach_quality: self.clubs[f.away].coach.quality,
                home: false,
                mods: crate::tactics::get(&ar.formation).mods,
                slots: ar.slots.clone(),
                captain: ar.captain,
                penalty_taker: ar.penalty,
                fk_taker: ar.free_kick,
                corner_taker: ar.corner,
            };
            let spots = |s: &Side, f: &str| {
                let t = crate::tactics::get(f);
                s.lineup.iter().zip(t.slots.iter()).map(|(&p, t)| (p, t.x as u8, t.y as u8)).collect::<Vec<_>>()
            };
            let lineups = vec![spots(&home, &hr.formation), spots(&away, &ar.formation)];
            let mut out = engine::play(&home, &away, &mut rng, knockout, agg);
            out.result.lineups = lineups;
            out
        };
        let mut res = out.result;
        // Affluence et billetterie (provisoire).
        let lvl = self.level(f.home);
        let big = self.clubs[f.away].reputation as f64 / 100.0;
        let fill = (0.35
            + self.clubs[f.home].reputation as f64 / 160.0
            + big * 0.15
            + rng.next_unit() * 0.1)
            .min(1.0);
        res.attendance = (self.clubs[f.home].capacity as f64 * fill) as u32;
        let gate = res.attendance as i64 * params::ticket_price(lvl) * 8 / 10;
        self.pay(f.home, gate, "billetterie", "Recette du match");
        // Primes de match versées aux joueurs (D-47, provisoire) : 4 % de la masse salariale hebdomadaire par victoire.
        if res.hg != res.ag && !intl {
            let w = if res.hg > res.ag { f.home } else { f.away };
            let payroll: i64 = self.squad(w).iter().map(|&q| self.players[q].wage).sum();
            self.pay(w, -(payroll * 4 / 100), "primes_joueurs", "Primes de victoire");
        }
        // Joueurs : stats, fatigue, forme, cartons, blessures.
        // Chaque match de son club purge un match de suspension, que le joueur soit sur la feuille ou non (V0.13).
        if !intl {
            for c in [f.home, f.away] {
                for p in self.squad(c) {
                    let s = &mut self.players[p].suspended;
                    *s = s.saturating_sub(1);
                }
            }
        }
        for (p, m) in &out.minutes {
            let pl = &mut self.players[*p];
            if *m > 0 && intl {
                pl.caps.0 += 1;
                pl.caps_season.0 += 1;
            } else if *m > 0 {
                pl.stats.apps += 1;
                pl.career_apps += 1;
            }
            pl.fatigue = pl
                .fatigue
                .saturating_add((*m as u32 * 30 / 90) as u8)
                .min(100);
        }
        for (p, r) in &out.ratings {
            let pl = &mut self.players[*p];
            if !intl {
                pl.stats.rating_sum += *r as u32;
            }
            pl.form = (pl.form as i32 + (*r as i32 - 60) / 6).clamp(-20, 20) as i8;
        }
        let goal_key = match &f.comp {
            Competition::Cup { .. } => Some("cup".to_string()),
            Competition::Euro { cup, .. } => Some(format!("euro{cup}")),
            Competition::SuperCup => Some("supercup".into()),
            Competition::UefaSuperCup => Some("uefa-supercup".into()),
            Competition::Intl { key, .. } => Some(format!("intl-{key}")),
            _ => None,
        };
        for e in &res.events {
            let Some(p) = e.player else { continue };
            if let ("goal", Some(k)) = (e.kind.as_str(), &goal_key) {
                match self.comp_goals.iter_mut().find(|g| g.1 == p && &g.0 == k) {
                    Some(g) => g.2 += 1,
                    None => self.comp_goals.push((k.clone(), p, 1)),
                }
            }
            // Les sélections ont leurs propres compteurs : rien ne s'ajoute aux statistiques de club.
            if intl && matches!(e.kind.as_str(), "goal" | "yellow" | "red") {
                if e.kind == "goal" {
                    self.players[p].caps.1 += 1;
                    self.players[p].caps_season.1 += 1;
                }
                continue;
            }
            match e.kind.as_str() {
                "goal" => {
                    self.players[p].stats.goals += 1;
                    self.players[p].career_goals += 1;
                    if let Some(a) = e.other {
                        self.players[a].stats.assists += 1;
                    }
                }
                "yellow" => {
                    self.players[p].stats.yellows += 1;
                    if self.players[p].stats.yellows % 5 == 0 {
                        self.players[p].suspended = (self.players[p].suspended + 1).min(params::MAX_SUSPENSION);
                    }
                }
                "red" => {
                    self.players[p].stats.reds += 1;
                    self.players[p].suspended = (self.players[p].suspended + 1).min(params::MAX_SUSPENSION);
                }
                "injury" => {
                    let days = 3 + rng.below(params::INJURY_SPREAD) as i64;
                    self.players[p].injured_until = f.day + days;
                    if days > 21 {
                        let (n, c) = (
                            self.players[p].name.clone(),
                            self.clubs[if e.home_side { f.home } else { f.away }]
                                .name
                                .clone(),
                        );
                        self.news(
                            "Joueurs",
                            &format!("Blessure grave pour {n}"),
                            &format!(
                                "Le joueur de {c} est absent pour environ {} semaines.",
                                days / 7
                            ),
                        );
                    }
                }
                _ => {}
            }
        }
        let (hg, ag) = (res.hg as i32, res.ag as i32);
        for (c, diff) in [(f.home, hg - ag), (f.away, ag - hg)] {
            for p in self.squad(c) {
                let m = &mut self.players[p].morale;
                *m = (*m as i32 + diff.signum() * 2).clamp(-20, 20) as i8;
            }
        }
        // Actualités issues du match.
        let (hn, an) = (
            self.clubs[f.home].name.clone(),
            self.clubs[f.away].name.clone(),
        );
        let (lh, la) = (self.level(f.home), self.level(f.away));
        if matches!(f.comp, Competition::Cup { .. })
            && ((hg > ag && lh >= la + 3) || (ag > hg && la >= lh + 3))
        {
            let (w, l) = if hg > ag { (&hn, &an) } else { (&an, &hn) };
            self.news(
                "Résultats",
                &format!("Exploit en Coupe : {w} fait tomber {l}"),
                &format!("Score : {hn} {hg}-{ag} {an}."),
            );
        } else if (hg - ag).abs() >= 5 {
            self.news(
                "Résultats",
                &format!("Large victoire : {hn} {hg}-{ag} {an}"),
                &format!("{}", f.comp.label(&|d| self.division_name(d))),
            );
        }
        let fixture_id = f.id;
        let mut stored = self.fixtures[i].clone();
        stored.result = Some(res.clone());
        self.outbox.results.push((stored, res.clone()));
        let mut light = res;
        light.lineups.clear();
        light
            .events
            .retain(|e| matches!(e.kind.as_str(), "yellow" | "red"));
        self.fixtures[i].result = Some(light);
        let played = self.fixtures[i].clone();
        self.euro_match_prize(&played);
        if intl {
            self.intl_after(&played, hg as u8, ag as u8);
        }
        if matches!(played.comp, Competition::SuperCup) {
            self.finish_supercup(&played);
        }
        if matches!(played.comp, Competition::UefaSuperCup) {
            self.finish_uefa_supercup(&played);
        }
        // Coupe : qualification.
        if let Competition::Cup { round, leg } = self.fixtures[i].comp.clone() {
            if round == 9 || leg == 2 {
                let fx = &self.fixtures[i];
                let r = fx.result.as_ref().unwrap();
                let (mut th, mut ta) = (r.hg as i32, r.ag as i32);
                if let Some(first) = fx
                    .tie_with
                    .and_then(|t| self.fixtures.iter().find(|x| x.id == t))
                    .and_then(|x| x.result.as_ref())
                {
                    th += first.ag as i32;
                    ta += first.hg as i32;
                }
                let home_wins =
                    th > ta || (th == ta && r.pens.map(|(a, b)| a > b).unwrap_or(false));
                let (w, l) = if home_wins {
                    (fx.home, fx.away)
                } else {
                    (fx.away, fx.home)
                };
                self.cup_alive.retain(|&c| c != l);
                if round == 9 {
                    let wn = self.clubs[w].name.clone();
                    self.title(w, "Coupe de Miréva");
                    self.pay(
                        w,
                        params::title_prize(self.level(w)),
                        "primes",
                        "Victoire en Coupe de Miréva",
                    );
                    self.news(
                        "Compétitions",
                        &format!("{wn} remporte la Coupe de Miréva"),
                        "Finale disputée au stade national.",
                    );
                }
                let _ = fixture_id;
            }
        }
    }

    /// SuperCoupe de Miréva : champion de King's League contre vainqueur de la Coupe ; en cas de doublé, contre le finaliste de la Coupe.
    fn schedule_supercup(&mut self) {
        if self.fixtures.iter().any(|f| matches!(f.comp, Competition::SuperCup)) {
            return;
        }
        let Some((cup, finalist)) = self.cup_finalists() else { return };
        let Some(div) = self.pyramid.divisions.iter().find(|d| d.level == 1).map(|d| d.id.clone()) else { return };
        let Some(champion) = self.standings(&div, "A").first().map(|r| r.club) else { return };
        let other = if cup == champion { finalist } else { cup };
        let day = season_dates(self.season).super_cup;
        self.add_fixture(day, Competition::SuperCup, champion, other, None);
        let (a, b) = (self.clubs[champion].name.clone(), self.clubs[other].name.clone());
        self.news("Compétitions", "L'affiche de la SuperCoupe est connue", &format!("{a}, champion, affronte {b}, {}. Match unique le {}.", if cup == champion { "finaliste de la Coupe" } else { "vainqueur de la Coupe" }, WorldDay(day).to_civil()));
    }

    /// (vainqueur, finaliste) de la Coupe de Miréva une fois la finale jouée.
    pub fn cup_finalists(&self) -> Option<(ClubIdx, ClubIdx)> {
        let f = self.fixtures.iter().find(|f| matches!(f.comp, Competition::Cup { round: 9, .. }) && f.result.is_some())?;
        let w = *self.cup_alive.first()?;
        Some((w, if w == f.home { f.away } else { f.home }))
    }

    fn finish_supercup(&mut self, f: &Fixture) {
        let r = f.result.as_ref().unwrap();
        let home = r.hg > r.ag || (r.hg == r.ag && r.pens.is_some_and(|(a, b)| a > b));
        let (w, l) = if home { (f.home, f.away) } else { (f.away, f.home) };
        let score = format!("{}-{}{}", r.hg, r.ag, r.pens.map(|(a, b)| format!(" ({a}-{b} t.a.b.)")).unwrap_or_default());
        let (wn, ln) = (self.clubs[w].name.clone(), self.clubs[l].name.clone());
        self.pay(w, params::title_prize(1) / 3, "primes", "Victoire en SuperCoupe de Miréva");
        self.title(w, "SuperCoupe de Miréva");
        self.supercup = Some((w, l, score.clone()));
        self.news("Compétitions", &format!("{wn} remporte la SuperCoupe de Miréva"), &format!("Victoire contre {ln}, {score}."));
    }

    fn comparative(&self, c: ClubIdx) -> ComparativeStats {
        let row = self
            .standings(&self.clubs[c].division, &self.clubs[c].group)
            .into_iter()
            .find(|r| r.club == c)
            .unwrap_or_default();
        ComparativeStats {
            club_uid: self.clubs[c].uid.clone(),
            played: row.played as u32,
            points: row.points as i64,
            goal_difference: row.gf as i64 - row.ga as i64,
            goals_for: row.gf as i64,
            wins: row.won as i64,
            fair_play_points: row.fair_play as i64,
            draw_lot: WorldSeed(self.seed)
                .stream(&format!("lot/{}/{}", self.season, self.clubs[c].uid))
                .next_u64(),
        }
    }

    pub(crate) fn rankings(
        &self,
    ) -> (
        BTreeMap<(String, String), Vec<String>>,
        BTreeMap<String, ComparativeStats>,
    ) {
        let mut rankings = BTreeMap::new();
        let mut stats = BTreeMap::new();
        for d in &self.pyramid.divisions {
            for g in &d.groups {
                let rows = self.standings(&d.id, &g.letter);
                rankings.insert(
                    (d.id.clone(), g.letter.clone()),
                    rows.iter()
                        .map(|r| self.clubs[r.club].uid.clone())
                        .collect(),
                );
                for r in rows {
                    stats.insert(self.clubs[r.club].uid.clone(), self.comparative(r.club));
                }
            }
        }
        (rankings, stats)
    }

    pub(crate) fn idx(&self, uid: &str) -> ClubIdx {
        self.clubs
            .iter()
            .position(|c| c.uid == uid)
            .expect("club connu")
    }

    fn schedule_playoffs(&mut self) {
        let (rankings, stats) = self.rankings();
        let input = SeasonInput {
            pyramid: &self.pyramid,
            rankings: &rankings,
            stats: &stats,
        };
        let Ok(ties) = playoff_ties(&input) else {
            return;
        };
        let (d1, d2) = season_dates(self.season).playoff_legs;
        for (k, t) in ties.iter().enumerate() {
            let (better, other) = (self.idx(&t.home_second_leg), self.idx(&t.other));
            let label = format!(
                "{} #{}",
                self.division_name(&self.clubs[better].division),
                k + 1
            );
            let first = self.add_fixture(
                d1,
                Competition::Playoff {
                    label: label.clone(),
                    leg: 1,
                },
                other,
                better,
                None,
            );
            let second = self.add_fixture(
                d2,
                Competition::Playoff { label, leg: 2 },
                better,
                other,
                Some(first),
            );
            if let Some(f) = self.fixtures.iter_mut().find(|f| f.id == first) {
                f.tie_with = Some(second);
            }
        }
        self.news(
            "Compétitions",
            "Barrages de montée",
            &format!(
                "{} confrontations aller-retour ; le mieux classé reçoit au retour.",
                ties.len()
            ),
        );
    }

    pub(crate) fn playoff_winners(&self, ties: &[fws_rules::season::PlayoffTie]) -> Vec<String> {
        ties.iter()
            .map(|t| {
                let better = self.idx(&t.home_second_leg);
                let second = self.fixtures.iter().find(|f| {
                    matches!(&f.comp, Competition::Playoff { leg: 2, .. }) && f.home == better
                });
                match second.and_then(|f| f.result.as_ref().map(|r| (f, r))) {
                    Some((f, r)) => {
                        let first = f
                            .tie_with
                            .and_then(|t| self.fixtures.iter().find(|x| x.id == t))
                            .and_then(|x| x.result.as_ref());
                        let (mut th, mut ta) = (r.hg as i32, r.ag as i32);
                        if let Some(fr) = first {
                            th += fr.ag as i32;
                            ta += fr.hg as i32;
                        }
                        let home_wins =
                            th > ta || (th == ta && r.pens.map(|(a, b)| a > b).unwrap_or(false));
                        if home_wins {
                            t.home_second_leg.clone()
                        } else {
                            t.other.clone()
                        }
                    }
                    None => t.home_second_leg.clone(),
                }
            })
            .collect()
    }

    /// Fin de saison : propositions sportives, en attente de validation MFA (décision obligatoire, §14).
    fn end_season(&mut self) {
        self.prepare_ceremony();
        self.world_ballon();
        self.send_mail(&["mfa"], None, "Compétitions", &format!("Rapport de fin de saison {}", self.season), "Les classements sont arrêtés : les propositions de promotions et de relégations attendent votre validation.", vec![crate::deals::MailAct { label: "Ouvrir le centre MFA".into(), kind: "page".into(), arg: "mfa".into() }]);
        for c in 0..self.clubs.len() {
            if self.clubs[c].controlled && self.clubs[c].kind == 0 {
                let n = self.clubs[c].name.clone();
                let t = self.standings(&self.clubs[c].division.clone(), &self.clubs[c].group.clone());
                let rank = t.iter().position(|r| r.club == c).map(|i| i + 1).unwrap_or(0);
                self.send_mail(&["president", "sporting_director", "coach"], Some(c), "Administratif", &format!("Rapport de fin de saison : {n}"), &format!("{n} termine {rank}e sur {}. Solde du club : {}.", t.len(), fws_core::Money(self.clubs[c].balance)), vec![crate::deals::MailAct { label: "Voir les finances".into(), kind: "page".into(), arg: "finances".into() }]);
            }
        }
        // Engagés européens de Miréva pour la saison suivante : King's League 1-3 LDC, 4-5 Europa League, 6 Conférence League.
        if let Some(d) = self.pyramid.divisions.iter().find(|d| d.level == 1).map(|d| d.id.clone()) {
            let t: Vec<ClubIdx> = self.standings(&d, "A").iter().map(|r| r.club).collect();
            if t.len() >= 6 {
                self.euro_next = vec![t[0..3].to_vec(), t[3..5].to_vec(), t[5..6].to_vec()];
            }
        }
        let (rankings, stats) = self.rankings();
        let input = SeasonInput {
            pyramid: &self.pyramid,
            rankings: &rankings,
            stats: &stats,
        };
        let ties = playoff_ties(&input).unwrap_or_default();
        let winners = self.playoff_winners(&ties);
        let mut draw = WorldSeed(self.seed).stream(&format!("groups/{}", self.season));
        match next_season(&input, &winners, &mut draw) {
            Ok((_, moves)) => self.proposed = Some(moves),
            Err(e) => self.notes.push(format!("Fin de saison impossible : {e:?}")),
        }
        self.pending.push(PendingDecision {
            kind: "validate_promotions".into(),
            title: format!(
                "Valider les montées et descentes {}-{}",
                self.season,
                self.season + 1
            ),
            role: "mfa".into(),
            day: self.day,
        });
        self.news(
            "Institutions",
            "Fin de saison : la MFA doit valider les montées et descentes",
            "La progression du temps reprendra après la décision.",
        );
    }

    /// Décision MFA : valide les mouvements proposés et lance la saison suivante.
    pub fn validate_promotions(&mut self, swaps: &[(String, String)]) -> Result<(), String> {
        let mut moves = self.proposed.clone().ok_or("aucune proposition en attente")?;
        crate::mfa::apply_swaps(self, &mut moves, swaps)?;
        self.proposed = None;
        // Archive.
        let mut arch = SeasonArchive {
            season: self.season,
            champions: vec![],
            cup_winner: None,
            top_scorer: None,
            tables: vec![],
            movements: vec![],
            supercup: self.supercup.clone().map(|(w, l, s)| (self.clubs[w].name.clone(), self.clubs[l].name.clone(), s)),
            others: self.euro.iter().filter_map(|e| e.winner.map(|w| (crate::euro::NAMES[e.cup as usize].to_string(), self.clubs[w].name.clone())))
                .chain(self.intl_history.iter().filter(|h| h.season == self.season).map(|h| (h.comp.clone(), h.winner.clone()))).collect(),
        };
        for d in self.pyramid.divisions.clone() {
            for g in &d.groups {
                let rows = self.standings(&d.id, &g.letter);
                if let Some(first) = rows.first() {
                    arch.champions.push((
                        d.name.clone(),
                        g.letter.clone(),
                        self.clubs[first.club].name.clone(),
                    ));
                    self.pay(
                        first.club,
                        params::title_prize(d.level),
                        "primes",
                        &format!("Titre {} {}", d.name, g.letter),
                    );
                    let t = if d.groups.len() > 1 { format!("Champion de {} {}", d.name, g.letter) } else { format!("Champion de {}", d.name) };
                    self.title(first.club, &t);
                }
                arch.tables.push((
                    d.name.clone(),
                    g.letter.clone(),
                    rows.into_iter()
                        .map(|r| (self.clubs[r.club].name.clone(), r))
                        .collect(),
                ));
            }
        }
        arch.cup_winner =
            (self.cup_alive.len() == 1).then(|| self.clubs[self.cup_alive[0]].name.clone());
        if let Some(p) = (0..self.players.len()).max_by_key(|&p| {
            (
                self.players[p].stats.goals,
                std::cmp::Reverse(self.players[p].uid.clone()),
            )
        }) {
            let pl = &self.players[p];
            arch.top_scorer = Some((
                pl.name.clone(),
                pl.club
                    .map(|c| self.clubs[c].name.clone())
                    .unwrap_or_default(),
                pl.stats.goals,
            ));
        }
        for m in &moves {
            let c = self.idx(&m.club);
            arch.movements.push((
                self.clubs[c].name.clone(),
                self.division_name(&m.from.0),
                self.division_name(&m.to.0),
                crate::mfa::reason_fr(&m.reason).into(),
            ));
            self.clubs[c].division = m.to.0.clone();
            self.clubs[c].group = m.to.1.clone();
            let up = self.pyramid.division(&m.to.0).map(|d| d.level).unwrap_or(9)
                < self
                    .pyramid
                    .division(&m.from.0)
                    .map(|d| d.level)
                    .unwrap_or(9);
            self.clubs[c].reputation =
                (self.clubs[c].reputation as i32 + if up { 4 } else { -4 }).clamp(5, 99) as u8;
        }
        let champs = arch
            .champions
            .iter()
            .take(1)
            .map(|c| c.2.clone())
            .collect::<Vec<_>>()
            .join("");
        self.outbox.archives.push(arch);
        self.archive_players();
        self.news(
            "Compétitions",
            &format!(
                "{champs} champion de King's League {}-{}",
                self.season,
                self.season + 1
            ),
            "Saison archivée.",
        );
        self.pending.retain(|p| p.kind != "validate_promotions");
        self.new_season();
        Ok(())
    }

    fn new_season(&mut self) {
        self.season += 1;
        let day = self.day;
        let mut rng = WorldSeed(self.seed).stream(&format!("season/{}", self.season));
        // Retour des prêts.
        for (p, owner, _) in std::mem::take(&mut self.loans) {
            self.players[p].club = Some(owner);
        }
        // Progression, vieillissement, retraite, contrats (provisoire).
        let mut retired = 0;
        for p in 0..self.players.len() {
            if self.players[p].retired {
                continue;
            }
            let age = self.players[p].age(WorldDay(day));
            if !self.players[p].edited {
                let gap = self.players[p].potential as i32 - self.players[p].gen() as i32;
                let delta: i32 = if age < 21 {
                    (gap / 3).max(0) + rng.below(3) as i32
                } else if age < 27 {
                    (gap / 4).max(0) + rng.below(3) as i32 - 1
                } else if age < 31 {
                    rng.below(3) as i32 - 1
                } else {
                    -(rng.below(4) as i32) - (age - 31) / 3
                };
                for a in self.players[p].attrs.iter_mut() {
                    *a = (*a as i32 + delta + rng.below(3) as i32 - 1).clamp(10, 99) as u8;
                }
            }
            let quit = (age >= params::RETIREMENT_PROPOSAL_AGE)
                || (age >= 34 && rng.below(100) < ((age - 33) * 18) as u64)
                || (age >= 31 && self.players[p].club.is_none() && rng.below(3) == 0);
            if quit {
                self.players[p].retired = true;
                self.players[p].club = None;
                retired += 1;
                continue;
            }
            self.players[p].stats = SeasonStats::default();
            self.players[p].suspended = 0;
            if let Some(c) = self.players[p].club {
                if self.players[p].contract_end_year <= self.season {
                    let roll = rng.below(1000);
                    // Un joueur de 85 GEN ou plus n'arrive presque jamais libre (V0.12).
                    let star = self.players[p].gen() >= 85 && roll < 990;
                    let keep = !self.clubs[c].controlled && (star || (age < 33 && roll < 750));
                    if keep || self.clubs[c].controlled {
                        self.players[p].contract_end_year = self.season
                            + 1
                            + rng.below(params::MAX_CONTRACT_YEARS as u64 - 1) as i32;
                        self.min_contract(p);
                        self.players[p].wage =
                            generate::wage_for(self.players[p].gen(), self.level(c));
                    } else {
                        self.players[p].club = None;
                    }
                }
            }
        }
        for c in 0..self.clubs.len() {
            self.clubs[c].points_penalty = 0;
        }
        let (promoted, released, arrived) = self.academy_new_season();
        self.career_position_changes();
        self.fill_nations(true);
        // Effectifs trop courts : signature de joueurs libres, sinon jeunes.
        for c in 0..self.clubs.len() {
            if self.clubs[c].kind != 0 {
                continue;
            }
            let mut sq = self.squad(c);
            while sq.len() < 20 {
                let pos = self.needed_pos(&sq);
                let floor = self.gen_floor(c);
                let free = (0..self.players.len())
                    .filter(|&p| self.players[p].club.is_none() && !self.players[p].retired && self.players[p].pos == pos && (self.players[p].gen() as i32 <= floor + 18 || (self.players[p].gen() >= 85 && self.level(c) == 1)))
                    .max_by_key(|&p| {
                        (
                            self.players[p].gen(),
                            std::cmp::Reverse(self.players[p].uid.clone()),
                        )
                    });
                match free {
                    Some(p) => {
                        self.players[p].club = Some(c);
                        self.players[p].contract_end_year = self.season + 2;
                        self.players[p].wage = generate::wage_for(self.players[p].gen(), self.level(c));
                        sq.push(p);
                    }
                    None => {
                        let mut p = generate::generated_player(
                            &mut rng,
                            format!(
                                "F{}-{}-{}",
                                self.season,
                                self.clubs[c].uid,
                                self.players.len()
                            ),
                            pos,
                            floor,
                            self.season,
                            Some(c),
                            false,
                        );
                        if self.is_foreign(c) {
                            p.nationality = self.country_name(c);
                        }
                        p.wage = generate::wage_for(p.gen(), self.level(c));
                        let p = self.with_profile(p);
                        sq.push(self.players.len());
                        self.players.push(p);
                    }
                }
            }
        }
        self.refill_foreign_budgets();
        self.mark_season_start();
        self.choose_formations();
        self.ai_debt_plans();
        self.schedule_season();
        self.news(
            "Institutions",
            &format!("Ouverture de la saison {}-{}", self.season, self.season + 1),
            &format!(
                "{retired} joueur(s) ont pris leur retraite ; centres de formation : {arrived} arrivées, {promoted} promotions, {released} départs."

            ),
        );
    }

    // ---------- IA des transferts ----------

    fn ai_transfers(&mut self) {
        let mut rng = WorldSeed(self.seed).stream(&format!("transfers/{}", self.day));
        // Un club ne vend plus quand son effectif devient trop court (V0.12).
        let mut size: Vec<usize> = self.squads().iter().map(|s| s.len()).collect();
        self.foreign_recruitment(&mut size);
        for c in 0..self.clubs.len() {
            if self.clubs[c].controlled
                || self.clubs[c].country != "MIR"
                || self.clubs[c].transfer_ban_until > self.day
                || rng.below(100) >= 12
            {
                continue;
            }
            let squad = self.squad(c);
            let (xi, _) = engine::pick_lineup(&squad, &self.players, self.day, &self.clubs[c].formation);
            let Some(&weak) = xi
                .iter()
                .min_by_key(|&&p| (self.players[p].gen(), self.players[p].uid.clone()))
            else {
                continue;
            };
            let pos = self.players[weak].pos;
            let need = self.players[weak].gen() + 3;
            let budget = (self.clubs[c].balance / 4).max(0);
            let lvl = self.level(c);
            let target = (0..self.players.len())
                .filter(|&p| {
                    let pl = &self.players[p];
                    !pl.retired
                        && pl.pos == pos
                        && pl.gen() >= need
                        && pl.age(WorldDay(self.day)) < 31
                        && pl.team == 0
                        && pl
                            .club
                            .map(|o| o != c && size[o] > 21 && !self.clubs[o].controlled && self.clubs[o].country == "MIR" && self.level(o) >= lvl)
                            .unwrap_or(true)
                        && self.market_value(p) <= budget
                })
                .min_by_key(|&p| {
                    (
                        self.market_value(p),
                        self.players[p].uid.clone(),
                    )
                });
            if let Some(p) = target {
                let fee = self.market_value(p);
                let from = self.players[p].club;
                if self.execute_transfer(p, c, fee, "transfert").is_ok() {
                    size[c] += 1;
                    if let Some(o) = from {
                        size[o] -= 1;
                    }
                }
            }
        }
    }

    /// Valeur marchande dans son contexte : division et réputation du club détenteur (D-46).
    pub fn market_value(&self, p: PlayerIdx) -> i64 {
        let v = self.players[p].value(WorldDay(self.day), self.season) as f64;
        let (lvl, rep) = match self.players[p].club {
            Some(c) => (self.level(c) as usize, self.clubs[c].reputation as f64),
            None => (5, 50.0),
        };
        round_eur((v * generate::LEVEL_VALUE[lvl.clamp(1, 9)] * (0.9 + rep / 500.0)) as i64)
    }

    /// Rang (0 = meilleur) du joueur dans l'effectif du club, par GEN.
    pub fn rank_in(&self, c: ClubIdx, p: PlayerIdx) -> usize {
        let g = self.players[p].gen();
        self.squad(c).iter().filter(|&&q| q != p && self.players[q].gen() > g).count()
    }

    /// Salaire proposé à la signature (centimes par semaine).
    pub fn signing_wage(&self, p: PlayerIdx, c: ClubIdx, years: i32) -> i64 {
        generate::wage_quote(&self.players[p], self.level(c), self.clubs[c].reputation, WorldDay(self.day), self.rank_in(c, p), years)
    }

    /// Prix demandé par le club vendeur pour un acheteur donné.
    pub fn asking_for(&self, p: PlayerIdx, buyer: ClubIdx) -> i64 {
        let pl = &self.players[p];
        let value = self.market_value(p);
        let Some(seller) = pl.club else { return 0 };
        let key = self.rank_in(seller, p) < 11;
        let young = pl.age(WorldDay(self.day)) < 23 && pl.potential as i32 - pl.gen() as i32 >= 8;
        let rich = self.clubs[seller].balance > 50_000_000_00;
        let brich = self.clubs[buyer].balance > value * 3;
        generate::asking_price(value, key, young, rich, pl.contract_end_year - self.season, brich)
    }

    pub fn execute_transfer(
        &mut self,
        p: PlayerIdx,
        to: ClubIdx,
        fee: i64,
        kind: &str,
    ) -> Result<(), String> {
        if self.players[p].club == Some(to) {
            return Err("le joueur appartient déjà à ce club".into());
        }
        if self.clubs[to].transfer_ban_until > self.day {
            return Err("ce club est sous interdiction de recrutement (MFA)".into());
        }
        let from = self.players[p].club;
        let name = self.players[p].name.clone();
        let to_name = self.clubs[to].name.clone();
        if fee > 0 {
            self.pay_sell_on(p, fee, to);
            self.pay(to, -fee, "transferts", &format!("Achat de {name}"));
            if let Some(f) = from {
                self.pay(f, fee, "transferts", &format!("Vente de {name}"));
            }
        }
        self.close_spell(p);
        self.players[p].club = Some(to);
        self.players[p].contract_end_year =
            self.season + 1 + (self.day as i32 % params::MAX_CONTRACT_YEARS);
        self.min_contract(p);
        self.players[p].wage = self.signing_wage(p, to, self.players[p].contract_end_year - self.season);
        self.outbox.transfers.push(Transfer {
            day: self.day,
            player: p,
            from,
            to,
            fee,
            kind: kind.into(),
        });
        let from_name = from
            .map(|f| self.clubs[f].name.clone())
            .unwrap_or_else(|| "libre".into());
        self.news(
            "Transferts",
            &format!("{name} rejoint {to_name}"),
            &format!(
                "En provenance de {from_name}, pour {}.",
                fws_core::Money(fee)
            ),
        );
        Ok(())
    }

    /// Offre d'un club contrôlé : le club vendeur (IA) accepte, refuse ou fait une contre-proposition.
    pub fn offer(&mut self, p: PlayerIdx, buyer: ClubIdx, fee: i64) -> Result<String, String> {
        if !self.clubs[buyer].controlled {
            return Err("seul un club que vous présidez peut faire une offre".into());
        }
        let value = self.market_value(p);
        let ask = self.asking_for(p, buyer);
        if self.players[p]
            .club
            .map(|c| self.clubs[c].controlled)
            .unwrap_or(false)
        {
            return Err(
                "transfert interne à vos clubs : utilisez un prêt ou un transfert direct".into(),
            );
        }
        if fee >= ask {
            self.execute_transfer(p, buyer, fee, "transfert")?;
            Ok(format!(
                "Offre acceptée : {} rejoint {}.",
                self.players[p].name, self.clubs[buyer].name
            ))
        } else if fee * 10 >= ask * 8 {
            Ok(format!(
                "Contre-proposition du club vendeur : {}.",
                fws_core::Money(ask)
            ))
        } else {
            Ok(format!(
                "Offre refusée. Valeur estimée : {}.",
                fws_core::Money(value)
            ))
        }
    }

    /// Prêt entre clubs de Miréva (§51 : tous les clubs simulés sont mirévéens).
    pub fn loan(&mut self, p: PlayerIdx, to: ClubIdx) -> Result<(), String> {
        let owner = self.players[p].club.ok_or("joueur sans club")?;
        if owner == to {
            return Err("même club".into());
        }
        if !self.clubs[owner].controlled {
            return Err("vous ne pouvez prêter que des joueurs de vos clubs".into());
        }
        if self.clubs[to].kind != 0 || self.clubs[to].country != "MIR" {
            return Err("prêt possible vers un club de Miréva seulement".into());
        }
        self.close_spell(p);
        self.loans.push((p, owner, to));
        self.players[p].club = Some(to);
        self.outbox.transfers.push(Transfer {
            day: self.day,
            player: p,
            from: Some(owner),
            to,
            fee: 0,
            kind: "prêt".into(),
        });
        self.news(
            "Transferts",
            &format!("{} prêté à {}", self.players[p].name, self.clubs[to].name),
            "Retour prévu en fin de saison.",
        );
        Ok(())
    }

    /// Dispositif d'un club contrôlé.
    pub fn set_formation(&mut self, c: ClubIdx, f: &str) -> Result<(), String> {
        if !self.clubs[c].controlled {
            return Err("dispositif réservé à vos clubs".into());
        }
        let f = crate::tactics::canonical(f).ok_or("dispositif inconnu")?;
        self.clubs[c].formation = f.into();
        Ok(())
    }

    /// Prolongation d'un joueur d'un club contrôlé (salaire hebdomadaire en centimes).
    pub fn renew(&mut self, p: PlayerIdx, years: i32, wage: i64) -> Result<String, String> {
        let c = self.players[p].club.ok_or("joueur sans club")?;
        if !self.clubs[c].controlled {
            return Err("prolongation réservée à vos clubs".into());
        }
        if !(1..=params::MAX_CONTRACT_YEARS as i32).contains(&years) {
            return Err(format!("durée de 1 à {} ans", params::MAX_CONTRACT_YEARS));
        }
        let ask = self.signing_wage(p, c, years);
        if wage * 10 < ask * 9 {
            return Err(format!("refus : le joueur demande au moins {} € par semaine", ask * 9 / 10 / 100));
        }
        self.players[p].contract_end_year = self.season + years;
        self.players[p].wage = wage;
        let name = self.players[p].name.clone();
        self.news("Transferts", &format!("{} prolonge à {}", name, self.clubs[c].name), &format!("Contrat jusqu'en {}.", self.season + years));
        Ok(format!("{} prolonge jusqu'en {}.", name, self.season + years))
    }

    /// Libère un joueur ; indemnité provisoire : 26 semaines de salaire.
    pub fn release(&mut self, p: PlayerIdx) -> Result<String, String> {
        let c = self.players[p].club.ok_or("joueur sans club")?;
        if !self.clubs[c].controlled {
            return Err("libération réservée à vos clubs".into());
        }
        let fee = self.players[p].wage * 26;
        self.pay(c, -fee, "indemnite", &format!("Résiliation : {}", self.players[p].name));
        self.close_spell(p);
        self.players[p].club = None;
        Ok(format!("Joueur libéré ; indemnité {} €.", fee / 100))
    }

    /// Meilleurs buteurs de l'histoire (actifs et retraités) et Hall of Fame (critère provisoire).
    pub fn records(&self) -> (Vec<(String, String, u32, u32, bool)>, Vec<(String, String, u32, u32)>) {
        let mut v: Vec<PlayerIdx> = (0..self.players.len()).filter(|&i| self.players[i].career_apps > 0).collect();
        v.sort_by_key(|&i| (std::cmp::Reverse(self.players[i].career_goals), std::cmp::Reverse(self.players[i].career_apps), i));
        let club = |i: PlayerIdx| self.players[i].club.map(|c| self.clubs[c].name.clone()).unwrap_or_else(|| "—".into());
        let top = v.iter().take(25).map(|&i| (self.players[i].name.clone(), club(i), self.players[i].career_goals, self.players[i].career_apps, self.players[i].retired)).collect();
        let hof = v.iter().filter(|&&i| self.players[i].retired && (self.players[i].career_goals >= 150 || self.players[i].career_apps >= 500))
            .map(|&i| (self.players[i].name.clone(), self.players[i].pos.label().to_string(), self.players[i].career_goals, self.players[i].career_apps)).collect();
        (top, hof)
    }

    pub fn inject(&mut self, c: ClubIdx, amount: i64) -> Result<(), String> {
        if !self.clubs[c].controlled {
            return Err("injection réservée à vos clubs".into());
        }
        if amount <= 0 {
            return Err("montant positif attendu".into());
        }
        self.pay(c, amount, "injection", "Apport du propriétaire");
        Ok(())
    }

    pub fn sanction(&mut self, c: ClubIdx, points: i32, fine: i64, ban_days: i64, reason: &str) {
        self.clubs[c].points_penalty += points;
        if fine > 0 {
            self.pay(c, -fine, "amende", reason);
        }
        if ban_days > 0 {
            self.clubs[c].transfer_ban_until = self.day + ban_days;
        }
        let n = self.clubs[c].name.clone();
        self.news(
            "Institutions",
            &format!("La MFA sanctionne {n}"),
            &format!(
                "{reason} — {points} point(s) retiré(s), amende {}.",
                fws_core::Money(fine)
            ),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn economy_is_sustainable_over_a_season() {
        let mut w = World::new(2027, fws_rules::official_pyramid(), &[], &[]);
        let start: Vec<i64> = w.clubs.iter().map(|c| c.balance).collect();
        let stop = AtomicBool::new(false);
        w.advance_to(w.day + 400, &stop);
        for lvl in 1..=9u8 {
            let mut d: Vec<i64> = (0..w.clubs.len()).filter(|&c| w.level(c) == lvl).map(|c| w.clubs[c].balance - start[c]).collect();
            d.sort();
            let med = d[d.len() / 2];
            eprintln!("niveau {lvl}: médiane {} €, min {} €", med / 100, d[0] / 100);
            assert!(med > -(params::tv_monthly(lvl) * 6), "niveau {lvl} : déficit médian {} €", med / 100);
        }
    }

    #[test]
    fn formation_contracts_and_records() {
        let mut w = World::new(2027, fws_rules::official_pyramid(), &[], &[]);
        let c = 0;
        w.clubs[c].controlled = true;
        let other = w.clubs.iter().position(|c| !c.controlled).unwrap();
        assert!(w.set_formation(other, "4-3-3").is_err());
        assert!(w.set_formation(c, "9-9-9").is_err());
        w.set_formation(c, "4-3-3").unwrap();
        let (xi, _) = engine::pick_lineup(&w.squad(c), &w.players, w.day, "4-3-3");
        assert_eq!(xi.len(), 11);
        // Chaque poste du dispositif est tenu par un joueur adapté (poste principal ou secondaire).
        let r = w.resolved_lineup(c, w.day);
        let fit = r.xi.iter().zip(&r.slots).map(|(&p, &s)| w.players[p].fit(s)).sum::<f64>() / 11.0;
        assert!(r.xi.len() == 11 && fit > 0.93, "adaptation moyenne {fit}");
        let p = w.squad(c)[0];
        assert!(w.renew(p, 3, 1).is_err(), "salaire trop bas refusé");
        w.renew(p, 3, w.players[p].wage * 2).unwrap();
        assert_eq!(w.players[p].contract_end_year, w.season + 3);
        let before = w.clubs[c].balance;
        let fee = w.players[p].wage * 26;
        w.release(p).unwrap();
        assert_eq!(w.clubs[c].balance, before - fee);
        assert!(w.players[p].club.is_none());
        let stop = AtomicBool::new(false);
        w.advance_to(w.day + 60, &stop);
        let (top, _) = w.records();
        assert!(!top.is_empty() && top[0].2 >= top.last().unwrap().2);
    }

    #[test]
    fn a_generated_world_plays_two_full_seasons_consistently() {
        let mut w = World::new(2027, fws_rules::official_pyramid(), &[], &[]);
        assert_eq!(w.clubs.iter().filter(|c| c.country == "MIR").count(), 512);
        assert_eq!(w.clubs.iter().filter(|c| c.country != "MIR" && c.kind == 0).count(), 59 + 52, "base mondiale et clubs fictifs");
        let names: std::collections::BTreeSet<String> = w.clubs.iter().filter(|c| c.country != "MIR" && c.kind == 0).map(|c| c.name.to_lowercase()).collect();
        assert_eq!(names.len(), 59 + 52, "aucun club étranger en double");
        assert!(w.squad(0).len() >= 20);
        let fixtures = w.fixtures.iter().filter(|f| matches!(f.comp, Competition::League { .. })).count();
        assert_eq!(fixtures, 4 * 380 + 27 * 240, "championnats aller-retour");
        // Phase de ligue européenne : 36×8/2 + 36×8/2 + 36×6/2 matchs, sans affiche répétée.
        for (cup, n) in [(0u8, 8usize), (1, 8), (2, 6)] {
            let e: Vec<(usize, usize)> = w.fixtures.iter().filter(|f| matches!(f.comp, Competition::Euro { cup: c, stage: 0, .. } if c == cup)).map(|f| (f.home.min(f.away), f.home.max(f.away))).collect();
            assert_eq!(e.len(), 36 * n / 2);
            assert_eq!(e.iter().collect::<std::collections::BTreeSet<_>>().len(), e.len(), "affiche répétée en coupe {cup}");
            assert_eq!(w.euro[cup as usize].clubs.len(), 36);
            assert!(w.euro[cup as usize].clubs.iter().any(|&c| w.is_fictional(c)), "clubs fictifs engagés");
        }
        // Centres de formation : 20 jeunes par club de Miréva.
        assert_eq!(w.players.iter().filter(|p| p.team != 0).count(), 512 * 20);
        let stop = AtomicBool::new(false);
        let r = w.advance_to(w.day + 3650, &stop);
        assert!(r.stopped.starts_with("Décision obligatoire"), "{r:?}");
        for e in &w.euro {
            assert_eq!(e.stage, 6, "{} terminée", crate::euro::NAMES[e.cup as usize]);
            assert!(e.winner.is_some());
        }
        // Chaque club joue au plus un match par jour.
        let mut seen = std::collections::BTreeSet::new();
        for f in &w.fixtures {
            assert!(seen.insert((f.day, f.home)) && seen.insert((f.day, f.away)), "deux matchs le même jour");
        }
        // Récompenses : nominés établis d'après les statistiques, choix du Directeur MFA, historique conservé.
        let cer = w.ceremony.clone().expect("cérémonie préparée en fin de saison");
        assert!(cer.awards.len() >= 12, "{} récompenses", cer.awards.len());
        assert!(!cer.awards.iter().any(|a| a.key == "ballon" || a.name.contains("Ballon")), "le Ballon d'Or n'existe plus");
        let best = cer.awards.iter().find(|a| a.key == "meilleur").unwrap();
        assert!(best.nominees.len() >= 3 && best.nominees[0].score >= best.nominees[1].score);
        assert!(w.mails.iter().any(|m| m.roles.contains(&"mfa".to_string()) && m.category == "Récompenses"));
        let msg = w.award_winner("meilleur", 1).unwrap();
        assert!(msg.contains("Meilleur joueur"), "{msg}");
        assert!(w.award_history.iter().any(|r| r.award.contains("Meilleur joueur") && r.winner == best.nominees[1].name));
        assert!(w.award_winner("meilleur", 0).is_err(), "un lauréat ne se change pas");
        // Statistiques des jeunes (matchs artificiels).
        assert!(w.players.iter().any(|p| p.team != 0 && p.stats.apps > 20));
        assert!(
            w.fixtures
                .iter()
                .filter(|f| matches!(f.comp, Competition::League { .. }))
                .all(|f| f.result.is_some()),
            "tous les matchs de championnat joués"
        );
        let cup_games = w
            .fixtures
            .iter()
            .filter(|f| matches!(f.comp, Competition::Cup { .. }))
            .count();
        assert_eq!(cup_games, 1021, "coupe à 512 clubs");
        assert_eq!(w.cup_alive.len(), 1);
        let goals: u32 = w
            .outbox
            .results
            .iter()
            .map(|(_, r)| (r.hg + r.ag) as u32)
            .sum();
        let avg = goals as f64 / w.outbox.results.len() as f64;
        assert!((1.5..4.5).contains(&avg), "buts par match : {avg}");
        // Classement cohérent avec les résultats.
        let rows = w.standings("kings-league", "A");
        assert_eq!(rows.iter().map(|r| r.played as u32).sum::<u32>(), 380 * 2);
        assert_eq!(
            rows.iter().map(|r| r.gf as i32 - r.ga as i32).sum::<i32>(),
            0
        );
        w.validate_promotions(&[]).unwrap();
        assert_eq!(w.season, 2028);
        for d in &w.pyramid.divisions {
            for g in &d.groups {
                assert_eq!(
                    w.clubs
                        .iter()
                        .filter(|c| c.division == d.id && c.group == g.letter)
                        .count(),
                    g.size as usize
                );
            }
        }
        let r = w.advance_to(w.day + 400, &stop);
        assert!(r.stopped.starts_with("Décision obligatoire"));
        w.validate_promotions(&[]).unwrap();
        assert_eq!(w.season, 2029);
    }

    #[test]
    fn market_values_and_wages_are_realistic_across_the_pyramid() {
        let w = World::new(2027, fws_rules::official_pyramid(), &[], &[]);
        let mut best: Vec<(u8, i64, i64, u8)> = vec![];
        for lvl in [1u8, 5, 9] {
            let p = (0..w.players.len())
                .filter(|&p| w.players[p].team == 0 && w.players[p].club.is_some_and(|c| w.clubs[c].country == "MIR" && w.level(c) == lvl))
                .max_by_key(|&p| w.players[p].gen()).unwrap();
            let c = w.players[p].club.unwrap();
            best.push((w.players[p].gen(), w.market_value(p) / 100, w.signing_wage(p, c, 3) / 100, lvl));
        }
        eprintln!("{best:?}");
        assert!(best[0].1 > 10_000_000, "meilleur de King's League : {:?}", best[0]);
        assert!(best[0].1 > best[1].1 * 5 && best[1].1 > best[2].1 * 3, "{best:?}");
        assert!(best[0].2 > best[2].2 * 50, "salaires : {best:?}");
        // Un jeune à fort potentiel vaut plus qu'un vétéran de même GEN.
        let mut young = w.players[0].clone();
        young.attrs = [80; 6];
        young.potential = 92;
        young.birth = (2027 - 19, 1, 1);
        young.contract_end_year = 2031;
        let mut old = young.clone();
        old.birth = (2027 - 34, 1, 1);
        old.potential = 80;
        let d = fws_core::WorldDay(0);
        assert!(young.value(d, 2027) > old.value(d, 2027) * 3);
    }

    #[test]
    fn negotiated_transfer_updates_finances_squad_and_mailbox() {
        let mut w = World::new(2027, fws_rules::official_pyramid(), &[], &[]);
        let me = (0..w.clubs.len()).find(|&c| w.clubs[c].country == "MIR" && w.level(c) == 1).unwrap();
        w.clubs[me].controlled = true;
        w.clubs[me].balance = 500_000_000_00;
        for c in 0..w.clubs.len() { if !w.clubs[c].controlled { w.clubs[c].balance = 800_000_000_00; } }
        let p = (0..w.players.len())
            .filter(|&p| w.players[p].team == 0 && w.players[p].club.is_some_and(|c| c != me && w.clubs[c].country == "MIR" && w.level(c) == 2))
            .max_by_key(|&p| w.players[p].gen()).unwrap();
        let seller = w.players[p].club.unwrap();
        let (b0, s0, n0) = (w.clubs[me].balance, w.clubs[seller].balance, w.squad(me).len());
        let id = w.open_buy(me, p).unwrap();
        // Offre trop basse : refusée, le solde ne bouge pas.
        let low = w.deal_offer(id, 1_000_00, 0, 0, None).unwrap();
        assert!(low.contains("rejette") || low.contains("insuffisante"), "{low}");
        assert_eq!(w.clubs[me].balance, b0);
        // Offre au prix demandé : accord entre clubs, puis le joueur négocie.
        let ask = w.deals.iter().find(|d| d.id == id).unwrap().ask;
        w.deal_offer(id, ask, 0, 5, None).unwrap();
        assert_eq!(w.deals.iter().find(|d| d.id == id).unwrap().stage, crate::deals::STAGE_PLAYER);
        assert!(w.deal_contract(id, 100, 3, 0, 0).unwrap().contains("refuse"));
        let want = w.negotiated_wage(p, me, 3);
        w.deal_contract(id, want, 3, 1_000_000_00, 0).unwrap();
        assert_eq!(w.players[p].club, Some(me));
        assert_eq!(w.players[p].wage, want);
        assert_eq!(w.clubs[me].balance, b0 - ask - 1_000_000_00);
        assert_eq!(w.clubs[seller].balance, s0 + ask);
        assert_eq!(w.squad(me).len(), n0 + 1);
        assert!(w.mails.iter().any(|m| m.category == "Transferts" && m.subject.contains("Transfert conclu")));
        // Revente avec pourcentage : l'ancien club perçoit 5 %.
        assert!(w.sell_ons.contains(&(p, seller, 5)));
        // Vente : le joueur est mis sur la liste, une offre arrive et se règle.
        w.list_player(p, 1_000_000_00).unwrap();
        for _ in 0..60 {
            w.day += 1;
            w.deals_tick();
            if w.deals.iter().any(|d| d.selling && d.stage == 0 && d.player == p) { break; }
        }
        let d = w.deals.iter().find(|d| d.selling && d.stage == 0 && d.player == p).expect("une offre est reçue").clone();
        assert!(w.mails.iter().any(|m| m.category == "Offres"));
        let before = w.clubs[me].balance;
        w.deal_sell_respond(d.id, "accept", 0).unwrap();
        assert_eq!(w.players[p].club, d.other);
        assert!(w.clubs[me].balance > before, "la vente est créditée");
    }

    #[test]
    fn same_seed_same_world() {
        let run = || {
            let mut w = World::new(9, fws_rules::official_pyramid(), &[], &[]);
            let stop = AtomicBool::new(false);
            w.advance_to(60, &stop);
            w.outbox
                .results
                .iter()
                .map(|(f, r)| (f.id, r.hg, r.ag))
                .collect::<Vec<_>>()
        };
        assert_eq!(run(), run());
    }
}
