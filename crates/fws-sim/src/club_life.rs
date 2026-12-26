//! Vie des clubs et des compétitions (V0.12) : entraîneurs, liste des prêts, plan de remboursement, rotation, SuperCoupe de l'UEFA, Ballon d'Or mondial.
//! Barèmes PROVISOIRES.

use crate::awards::{AwardRecord, Nominee};
use crate::deals::MailAct;
use crate::lineup::Resolved;
use crate::model::*;
use crate::schedule::{day_of, season_dates};
use crate::world::World;
use crate::{names, params, tactics};
use fws_core::{Money, WorldDay};
use fws_rng::WorldSeed;
use serde::{Deserialize, Serialize};

pub const BALLON: &str = "Ballon d'Or mondial";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BallonYear {
    pub season: i32,
    pub top: Vec<Nominee>,
}

/// Entraîneur disponible sur le marché.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoachOffer {
    pub name: String,
    pub quality: u8,
    pub formation: String,
    /// Prime de signature, en centimes.
    pub cost: i64,
}

/// Remboursement renforcé d'une dette pour une saison donnée (pourcentage de la mensualité normale).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DebtPlan {
    pub club: ClubIdx,
    pub debt: u32,
    pub season: i32,
    pub percent: i64,
}

impl World {
    // ---------- Équilibrage V0.13 ----------
    /// Clubs étrangers : niveau légèrement baissé, contrats d'au moins deux ans ; suspensions plafonnées. Appliqué une seule fois.
    pub(crate) fn tune_v13(&mut self) {
        if self.tuning >= 13 {
            return;
        }
        self.tuning = 13;
        let m = params::FOREIGN_MALUS;
        for c in self.clubs.iter_mut() {
            if c.country != "MIR" && c.kind == 0 {
                c.gen_range = c.gen_range.map(|(a, b)| (a.saturating_sub(m), b.saturating_sub(m)));
            }
        }
        for p in 0..self.players.len() {
            self.players[p].suspended = self.players[p].suspended.min(params::MAX_SUSPENSION);
            if !self.players[p].club.is_some_and(|c| self.clubs[c].country != "MIR" && self.clubs[c].kind == 0) {
                continue;
            }
            let pl = &mut self.players[p];
            pl.gen_adj = pl.gen_adj.saturating_sub(m as i8);
            pl.potential = pl.potential.saturating_sub(m).max(pl.gen());
            if pl.start.0 > 0 {
                pl.start.0 = pl.gen();
            }
            self.min_contract(p);
        }
    }

    /// Hors championnat de Miréva, un contrat dure au moins deux ans.
    pub(crate) fn min_contract(&mut self, p: PlayerIdx) {
        if self.players[p].club.is_some_and(|c| self.clubs[c].country != "MIR" && self.clubs[c].kind == 0) {
            self.players[p].contract_end_year = self.players[p].contract_end_year.max(self.season + 2);
        }
    }

    // ---------- Recrutement par les clubs européens (V0.13) ----------
    /// Budget de recrutement minimal des clubs étrangers, renouvelé chaque saison (leurs revenus ne sont pas simulés).
    pub(crate) fn refill_foreign_budgets(&mut self) {
        for c in self.clubs.iter_mut() {
            if c.country != "MIR" && c.kind == 0 {
                let r = (c.reputation as i64 - 60).max(2);
                c.balance = c.balance.max((r * r / 6 + 5) * 1_000_000_00);
            }
        }
    }

    /// En période de transferts, un club européen achète parfois un joueur d'un club de Miréva géré par l'IA.
    pub(crate) fn foreign_recruitment(&mut self, size: &mut [usize]) {
        let mut rng = WorldSeed(self.seed).stream(&format!("foreign-buys/{}", self.day));
        let squads = self.squads();
        for c in 0..self.clubs.len() {
            if self.clubs[c].country == "MIR" || self.clubs[c].kind != 0 || size[c] >= 30 || rng.below(100) >= params::FOREIGN_BUY_PERCENT {
                continue;
            }
            let budget = self.clubs[c].balance / 2;
            let mut g: Vec<u8> = squads[c].iter().map(|&p| self.players[p].gen()).collect();
            g.sort_unstable_by(|a, b| b.cmp(a));
            let Some(&level) = g.get(15.min(g.len().saturating_sub(1))) else { continue };
            let day = WorldDay(self.day);
            let mut v: Vec<PlayerIdx> = (0..self.players.len())
                .filter(|&p| {
                    let pl = &self.players[p];
                    !pl.retired && pl.team == 0 && pl.gen() > level && pl.age(day) < 30
                        && pl.club.is_some_and(|o| self.clubs[o].country == "MIR" && self.clubs[o].kind == 0 && !self.clubs[o].controlled && size[o] > 21)
                        && !self.loans.iter().any(|l| l.0 == p)
                        && self.market_value(p) <= budget
                })
                .collect();
            v.sort_by_key(|&p| (std::cmp::Reverse(self.players[p].gen()), self.players[p].uid.clone()));
            v.truncate(5);
            if v.is_empty() {
                continue;
            }
            let p = v[rng.below(v.len() as u64) as usize];
            let (from, fee) = (self.players[p].club, self.market_value(p));
            if self.execute_transfer(p, c, fee, "transfert").is_ok() {
                size[c] += 1;
                if let Some(o) = from {
                    size[o] -= 1;
                }
                let (pn, cn) = (self.players[p].name.clone(), self.clubs[c].name.clone());
                self.news("Transferts", &format!("{pn} rejoint {cn}"), &format!("Transfert à l'étranger pour {}.", Money(fee)));
            }
        }
    }

    // ---------- Entraîneurs ----------
    fn coach_cost(&self, c: ClubIdx, quality: u8) -> i64 {
        round_eur(params::tv_monthly(self.level(c)) * quality as i64 / 400)
    }

    /// Indemnité due à l'entraîneur en place en cas de licenciement.
    pub fn coach_severance(&self, c: ClubIdx) -> i64 {
        if self.interim.contains(&c) { 0 } else { self.coach_cost(c, self.clubs[c].coach.quality) }
    }

    /// Entraîneurs disponibles pour un club : la liste est renouvelée chaque mois, elle comprend les entraîneurs récemment licenciés.
    pub fn coach_market(&self, c: ClubIdx) -> Vec<CoachOffer> {
        let civ = WorldDay(self.day).to_civil();
        let mut rng = WorldSeed(self.seed).stream(&format!("coaches/{}/{}/{}", self.clubs[c].uid, civ.year, civ.month));
        let base = params::generated_level_gen(self.level(c));
        let mut v: Vec<CoachOffer> = self.free_coaches.iter().filter(|x| x.quality as i32 <= base + 25).cloned().collect();
        for _ in 0..8 {
            let q = (base + rng.below(26) as i32 - 5).clamp(20, 95) as u8;
            v.push(CoachOffer { name: names::person(&mut rng), quality: q, formation: tactics::ALL[rng.below(tactics::ALL.len() as u64) as usize].into(), cost: 0 });
        }
        for x in v.iter_mut() {
            x.cost = self.coach_cost(c, x.quality);
        }
        v.retain(|x| !self.clubs.iter().any(|k| k.coach.name == x.name));
        v.sort_by(|a, b| b.quality.cmp(&a.quality).then(a.name.cmp(&b.name)));
        v.dedup_by(|a, b| a.name == b.name);
        v
    }

    /// Licencie l'entraîneur : indemnité versée, l'adjoint assure l'intérim jusqu'au recrutement.
    pub fn fire_coach(&mut self, c: ClubIdx) -> Result<String, String> {
        if !self.clubs[c].controlled || self.clubs[c].kind != 0 {
            return Err("réservé à vos clubs".into());
        }
        if self.interim.contains(&c) {
            return Err("l'équipe est déjà confiée à un intérimaire : recrutez un entraîneur".into());
        }
        let fee = self.coach_severance(c);
        if fee > self.clubs[c].balance {
            return Err(format!("le solde du club ne couvre pas l'indemnité de {}", Money(fee)));
        }
        let old = self.clubs[c].coach.clone();
        self.pay(c, -fee, "indemnite", &format!("Licenciement de {}", old.name));
        self.free_coaches.push(CoachOffer { name: old.name.clone(), quality: old.quality, formation: self.clubs[c].formation.clone(), cost: 0 });
        if self.free_coaches.len() > 12 {
            self.free_coaches.remove(0);
        }
        self.clubs[c].coach = Coach { name: "Adjoint (intérim)".into(), quality: old.quality.saturating_sub(8).max(20), provenance: Provenance::Generated };
        self.interim.push(c);
        let club = self.clubs[c].name.clone();
        self.news("Clubs", &format!("{club} se sépare de {}", old.name), "Son adjoint assure l'intérim.");
        Ok(format!("{} est licencié (indemnité : {}). L'adjoint assure l'intérim.", old.name, Money(fee)))
    }

    /// Recrute un entraîneur du marché ; l'entraîneur en place est licencié au passage.
    pub fn hire_coach(&mut self, c: ClubIdx, name: &str) -> Result<String, String> {
        if !self.clubs[c].controlled || self.clubs[c].kind != 0 {
            return Err("réservé à vos clubs".into());
        }
        let x = self.coach_market(c).into_iter().find(|x| x.name == name).ok_or("cet entraîneur n'est plus disponible")?;
        if x.cost + self.coach_severance(c) > self.clubs[c].balance {
            return Err("le solde du club ne couvre pas la prime de signature et l'indemnité".into());
        }
        if !self.interim.contains(&c) {
            self.fire_coach(c)?;
        }
        self.interim.retain(|k| *k != c);
        self.free_coaches.retain(|k| k.name != x.name);
        self.pay(c, -x.cost, "indemnite", &format!("Prime de signature de l'entraîneur {}", x.name));
        self.clubs[c].coach = Coach { name: x.name.clone(), quality: x.quality, provenance: Provenance::Generated };
        self.clubs[c].formation = x.formation.clone();
        self.clubs[c].tactics = vec![x.formation.clone()];
        for p in self.squad(c) {
            // Un nouvel entraîneur relance le groupe.
            self.players[p].morale = (self.players[p].morale + 4).min(20);
        }
        let club = self.clubs[c].name.clone();
        self.news("Clubs", &format!("{} nommé entraîneur de {club}", x.name), &format!("Dispositif préféré : {}.", x.formation));
        Ok(format!("{} est le nouvel entraîneur de {club} (qualité {}, prime {}).", x.name, x.quality, Money(x.cost)))
    }

    // ---------- Liste des prêts ----------
    pub fn list_loan(&mut self, p: PlayerIdx, on: bool) -> Result<String, String> {
        let c = self.players[p].club.ok_or("joueur sans club")?;
        if !self.clubs[c].controlled || self.clubs[c].kind != 0 {
            return Err("réservé aux joueurs de vos clubs".into());
        }
        if self.loans.iter().any(|l| l.0 == p) {
            return Err("ce joueur est déjà prêté".into());
        }
        self.loan_listed.retain(|q| *q != p);
        if on {
            self.loan_listed.push(p);
        }
        Ok(format!("{} {}.", self.players[p].name, if on { "est sur la liste des prêts" } else { "est retiré de la liste des prêts" }))
    }

    /// Clubs de Miréva où le joueur aurait du temps de jeu.
    pub fn loan_suitors(&self, p: PlayerIdx) -> Vec<ClubIdx> {
        let g = self.players[p].gen() as i32;
        let line = self.players[p].pos.line();
        let squads = self.squads();
        let mut v: Vec<ClubIdx> = (0..self.clubs.len())
            .filter(|&c| self.clubs[c].country == "MIR" && self.clubs[c].kind == 0 && !self.clubs[c].controlled && Some(c) != self.players[p].club)
            .filter(|&c| {
                let sq: Vec<i32> = squads[c].iter().copied().filter(|&q| self.players[q].pos.line() == line).map(|q| self.players[q].gen() as i32).collect();
                let avg = sq.iter().sum::<i32>() / sq.len().max(1) as i32;
                g >= avg && g <= avg + 14
            })
            .collect();
        v.sort_by_key(|&c| (std::cmp::Reverse(self.clubs[c].reputation), c));
        v.truncate(6);
        v
    }

    pub(crate) fn loans_tick(&mut self) {
        let mut rng = WorldSeed(self.seed).stream(&format!("loan-offers/{}", self.day));
        self.loan_listed.retain(|&p| !self.players[p].retired && self.players[p].club.is_some_and(|c| self.clubs[c].controlled) && !self.loans.iter().any(|l| l.0 == p));
        for p in self.loan_listed.clone() {
            if rng.below(100) >= 25 {
                continue;
            }
            let v = self.loan_suitors(p);
            if v.is_empty() {
                continue;
            }
            let b = v[rng.below(v.len() as u64) as usize];
            let arg = format!("{}|{}", self.players[p].uid, self.clubs[b].uid);
            if self.mails.iter().any(|m| !m.done && m.acts.iter().any(|a| a.arg == arg)) {
                continue;
            }
            let (bn, pn) = (self.clubs[b].name.clone(), self.players[p].name.clone());
            let act = |l: &str, k: &str| MailAct { label: l.into(), kind: k.into(), arg: arg.clone() };
            self.send_mail(&["president", "sporting_director"], self.players[p].club, "Offres", &format!("{bn} demande le prêt de {pn}"), &format!("{bn} ({}) souhaite accueillir {pn} jusqu'à la fin de la saison.", self.division_name(&self.clubs[b].division)), vec![act("Accepter le prêt", "loan_accept"), act("Refuser", "loan_refuse")]);
        }
    }

    pub(crate) fn loan_accept(&mut self, arg: &str) -> Result<String, String> {
        let (pu, cu) = arg.split_once('|').ok_or("offre invalide")?;
        let p = self.players.iter().position(|p| p.uid == pu).ok_or("joueur inconnu")?;
        let c = self.clubs.iter().position(|c| c.uid == cu).ok_or("club inconnu")?;
        if self.loans.iter().any(|l| l.0 == p) {
            return Err("ce joueur est déjà prêté".into());
        }
        self.loan(p, c)?;
        self.loan_listed.retain(|q| *q != p);
        self.listed.retain(|(q, _)| *q != p);
        Ok(format!("{} est prêté à {} jusqu'à la fin de la saison.", self.players[p].name, self.clubs[c].name))
    }

    // ---------- Dette : années de remboursement renforcé ----------
    pub fn set_debt_plan(&mut self, c: ClubIdx, debt: u32, season: i32, percent: i64) -> Result<String, String> {
        if !self.clubs[c].debts.iter().any(|d| d.id == debt && d.remaining > 0) {
            return Err("dette inconnue ou soldée".into());
        }
        if season < self.season || season > self.season + 30 {
            return Err("saison invalide".into());
        }
        if !(100..=2000).contains(&percent) {
            return Err("le remboursement va de 1 à 20 fois la mensualité normale".into());
        }
        self.debt_plans.retain(|x| !(x.club == c && x.debt == debt && x.season == season) && x.season >= self.season);
        if percent > 100 {
            self.debt_plans.push(DebtPlan { club: c, debt, season, percent });
        }
        Ok(if percent > 100 { format!("Saison {season}/{} : remboursement de {} fois la mensualité normale, tant que le solde le permet.", season + 1, percent as f64 / 100.0) } else { format!("Saison {season}/{} : mensualité normale.", season + 1) })
    }

    /// Capital à rembourser ce mois-ci : renforcé si une année renforcée est prévue et que le solde reste sain.
    pub(crate) fn debt_principal(&self, c: ClubIdx, d: &crate::debts::Debt) -> i64 {
        let normal = d.monthly.min(d.remaining);
        let Some(x) = self.debt_plans.iter().find(|x| x.club == c && x.debt == d.id && x.season == self.season) else { return normal };
        let more = round_eur(d.monthly * x.percent / 100).min(d.remaining);
        if self.clubs[c].balance >= more + d.next_interest() { more } else { normal }
    }

    /// Les clubs de l'IA dont la trésorerie est confortable remboursent davantage cette saison-là.
    pub(crate) fn ai_debt_plans(&mut self) {
        for c in 0..self.clubs.len() {
            if self.clubs[c].controlled || self.clubs[c].kind != 0 || self.clubs[c].country != "MIR" {
                continue;
            }
            let due: i64 = self.clubs[c].debts.iter().filter(|d| d.remaining > 0).map(|d| d.monthly).sum();
            if due > 0 && self.clubs[c].balance > due * 60 {
                let ids: Vec<u32> = self.clubs[c].debts.iter().filter(|d| d.remaining > 0).map(|d| d.id).collect();
                for id in ids {
                    let _ = self.set_debt_plan(c, id, self.season, 250);
                }
            }
        }
    }

    // ---------- Rotation ----------
    fn squad_level(&self, c: ClubIdx) -> i32 {
        let mut g: Vec<i32> = self.squad(c).iter().map(|&p| self.players[p].gen() as i32).collect();
        g.sort_unstable_by(|a, b| b.cmp(a));
        g.iter().take(14).sum::<i32>() / g.len().clamp(1, 14) as i32
    }

    /// Un match compte moins pour un club : adversaire nettement plus faible hors tours décisifs, ou premiers tours de coupe.
    pub fn minor_match(&self, c: ClubIdx, opp: ClubIdx, f: &Fixture) -> bool {
        let gap = self.squad_level(c) - self.squad_level(opp);
        match &f.comp {
            Competition::Friendly => true,
            Competition::Cup { round, .. } => gap >= 6 && *round <= 6,
            Competition::Euro { stage: 0, md, .. } => gap >= 10 || (*md >= 7 && gap >= 5),
            Competition::League { .. } => gap >= 14,
            _ => false,
        }
    }

    /// Composition d'un match : l'entraîneur fait tourner quand la rencontre compte moins. Une composition enregistrée par le joueur est respectée.
    pub fn match_lineup(&self, c: ClubIdx, opp: ClubIdx, f: &Fixture) -> Resolved {
        let mut r = self.rotated_lineup(c, opp, f);
        // Banc trop court pour cinq changements : des U19 du centre de formation complètent la feuille de match.
        let field = |r: &Resolved| r.bench.iter().filter(|&&p| self.players[p].pos != Pos::G).count();
        if field(&r) < 6 {
            for p in self.academy(c, 19) {
                if field(&r) >= 6 {
                    break;
                }
                let pl = &self.players[p];
                if pl.pos != Pos::G && pl.injured_until <= f.day && pl.suspended == 0 && !r.xi.contains(&p) && !r.bench.contains(&p) {
                    r.bench.push(p);
                }
            }
        }
        r
    }

    fn rotated_lineup(&self, c: ClubIdx, opp: ClubIdx, f: &Fixture) -> Resolved {
        let mut r = self.resolved_lineup(c, f.day);
        let own = self.clubs[c].controlled && !self.clubs[c].lineups.is_empty();
        if own || !self.minor_match(c, opp, f) {
            return r;
        }
        let squad = self.squad(c);
        // Six titulaires de champ au repos : les plus fatigués, puis les plus forts.
        let mut rest: Vec<PlayerIdx> = r.xi.iter().copied().filter(|&p| self.players[p].pos != Pos::G).collect();
        rest.sort_by_key(|&p| (std::cmp::Reverse(self.players[p].fatigue / 10), std::cmp::Reverse(self.players[p].gen()), self.players[p].uid.clone()));
        // Championnat : trois changements ; coupes : six. Un effectif court tourne moins.
        rest.truncate(if matches!(f.comp, Competition::League { .. }) || squad.len() < 22 { 3 } else { 6 });
        let pool: Vec<PlayerIdx> = squad.iter().copied().filter(|p| !rest.contains(p)).collect();
        let (xi, slots, mut bench) = tactics::best_xi(&pool, &self.players, f.day, &r.formation);
        if xi.len() == 11 && slots.iter().filter(|s| **s == Pos::G).count() == 1 {
            bench.extend(rest);
            bench.truncate(9);
            r.xi = xi;
            r.slots = slots;
            r.bench = bench;
        }
        r
    }

    // ---------- SuperCoupe de l'UEFA ----------
    pub(crate) fn remember_euro_winners(&mut self) {
        let w = |cup: u8| self.euro.iter().find(|e| e.cup == cup).and_then(|e| e.winner);
        self.uefa_next = match (w(0), w(1)) { (Some(a), Some(b)) if a != b => Some((a, b)), _ => None };
    }

    pub(crate) fn schedule_uefa_supercup(&mut self) {
        let named = |n: &str| self.clubs.iter().position(|c| c.kind == 0 && c.name == n);
        let tie = if self.season == 2027 { named(params::UEFA_SUPERCUP_2027.0).zip(named(params::UEFA_SUPERCUP_2027.1)) } else { self.uefa_next };
        let Some((a, b)) = tie else { return };
        let dates = season_dates(self.season);
        let busy = |d: i64| dates.cup_legs.iter().any(|x| (x - d).abs() <= 1) || self.fixtures.iter().any(|f| (f.day - d).abs() <= 1 && [f.home, f.away].iter().any(|c| *c == a || *c == b));
        let first = day_of(self.season, 8, 11);
        let Some(day) = (first..first + 40).find(|&d| !busy(d)) else { return };
        self.add_fixture(day, Competition::UefaSuperCup, a, b, None);
        let (an, bn) = (self.clubs[a].name.clone(), self.clubs[b].name.clone());
        self.news("Compétitions", "SuperCoupe de l'UEFA", &format!("{an} affronte {bn} le {}.", WorldDay(day).to_civil()));
    }

    pub(crate) fn finish_uefa_supercup(&mut self, f: &Fixture) {
        let Some(r) = f.result.as_ref() else { return };
        let home = r.hg > r.ag || (r.hg == r.ag && r.pens.is_some_and(|(a, b)| a > b));
        let (w, l) = if home { (f.home, f.away) } else { (f.away, f.home) };
        let score = format!("{}-{}{}", r.hg, r.ag, r.pens.map(|(a, b)| format!(" ({a}-{b} t.a.b.)")).unwrap_or_default());
        let (wn, ln) = (self.clubs[w].name.clone(), self.clubs[l].name.clone());
        self.pay(w, params::UEFA_SUPERCUP_PRIZE.0 * 100, "primes_europe", "SuperCoupe de l'UEFA : victoire");
        self.pay(l, params::UEFA_SUPERCUP_PRIZE.1 * 100, "primes_europe", "SuperCoupe de l'UEFA : finaliste");
        self.title(w, "SuperCoupe de l'UEFA");
        self.uefa_supercup.push((self.season, wn.clone(), ln.clone(), score.clone()));
        self.news("Compétitions", &format!("{wn} remporte la SuperCoupe de l'UEFA"), &format!("Victoire contre {ln}, {score}."));
    }

    // ---------- Ballon d'Or mondial ----------
    /// Classement des dix meilleurs joueurs du monde, tous clubs confondus. Attribué automatiquement en fin de saison.
    /// Les championnats étrangers ne sont pas simulés : la production est donc comparée par match joué.
    pub(crate) fn world_ballon(&mut self) {
        let season = self.season;
        if self.ballon.iter().any(|b| b.season == season) {
            return;
        }
        let mut v: Vec<(f64, PlayerIdx)> = vec![];
        for (i, p) in self.players.iter().enumerate() {
            let Some(c) = p.club else { continue };
            if p.team != 0 || p.retired || p.stats.apps < 6 || p.gen() < 75 || self.clubs[c].kind != 0 {
                continue;
            }
            let per = |n: u16| n as f64 / p.stats.apps.max(12) as f64;
            let out = match p.pos.line() {
                0 => per(p.stats.clean_sheets) * 14.0,
                1 => per(p.stats.goals) * 30.0 + per(p.stats.assists) * 20.0 + per(p.stats.clean_sheets) * 6.0,
                2 => per(p.stats.goals) * 24.0 + per(p.stats.assists) * 20.0,
                _ => per(p.stats.goals) * 18.0 + per(p.stats.assists) * 12.0,
            };
            let titles: f64 = p.titles.iter().filter(|t| t.0 == season).map(|t| if t.1.contains("Ligue des Champions") || t.1.contains("Coupe du monde") { 6.0 } else if t.1.contains("Champion de King") || t.1.contains("Europa") || t.1.contains("Euro") { 3.0 } else { 1.0 }).sum();
            v.push((p.gen() as f64 * 1.6 + out + (p.avg_rating() - 6.0) * 4.0 + titles.min(12.0) + (p.stats.apps as f64 / 40.0).min(1.0) * 5.0, i));
        }
        v.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap().then(self.players[a.1].uid.cmp(&self.players[b.1].uid)));
        let top: Vec<Nominee> = v.iter().take(10).map(|&(score, i)| {
            let p = &self.players[i];
            let c = p.club.unwrap();
            let t: Vec<&str> = p.titles.iter().filter(|t| t.0 == season).map(|t| t.1.as_str()).collect();
            Nominee {
                name: p.name.clone(), club: self.clubs[c].name.clone(), club_uid: self.clubs[c].uid.clone(), player_uid: Some(p.uid.clone()), pos: p.pos.label().into(), gen: p.gen(),
                stats: format!("{} match(s), {} but(s), {} passe(s), note {:.2}", p.stats.apps, p.stats.goals, p.stats.assists, p.avg_rating()),
                reason: if t.is_empty() { "Performances individuelles".into() } else { t.join(", ") }, score,
            }
        }).collect();
        let Some(w) = top.first().cloned() else { return };
        self.award_history.push(AwardRecord { season, award: BALLON.into(), winner: w.name.clone(), club: w.club.clone(), club_uid: w.club_uid.clone(), player_uid: w.player_uid.clone(), by_default: false });
        let list = top.iter().enumerate().map(|(i, n)| format!("{}. {} ({})", i + 1, n.name, n.club)).collect::<Vec<_>>().join(" · ");
        self.news("Récompenses", &format!("{BALLON} {season} : {}", w.name), &list);
        self.ballon.push(BallonYear { season, top });
    }
}
