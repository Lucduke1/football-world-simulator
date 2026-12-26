//! Historique de carrière (V0.10) : une ligne par joueur et par saison, passages par club, titres ; mise à niveau des anciennes parties.

use crate::model::*;
use crate::tactics;
use crate::world::World;
use fws_core::WorldDay;
use fws_rng::WorldSeed;
use serde::Deserialize;
use std::collections::BTreeMap;

const OSIRIS: &str = include_str!("../../../data/world/osiris.json");

#[derive(Deserialize)]
struct OFile {
    clubs: Vec<OClub>,
    alt: BTreeMap<String, Vec<String>>,
}
#[derive(Deserialize)]
struct OClub {
    name: String,
    budget: i64,
    debt: i64,
    philosophy: String,
    tactic: String,
    others: Vec<String>,
}

/// Version des données du monde ; `upgrade` complète les parties plus anciennes.
pub const VERSION: u32 = 10;

impl World {
    /// Changement de club : ferme le passage en cours et mémorise les statistiques acquises.
    pub(crate) fn close_spell(&mut self, p: PlayerIdx) {
        let Some(c) = self.players[p].club else { return };
        let (name, uid) = (self.clubs[c].name.clone(), self.clubs[c].uid.clone());
        let pl = &mut self.players[p];
        let now = (pl.stats.apps, pl.stats.goals, pl.stats.assists);
        let a = pl.at_arrival;
        pl.spells.push(Spell { club: name, club_uid: uid, apps: now.0.saturating_sub(a.0), goals: now.1.saturating_sub(a.1), assists: now.2.saturating_sub(a.2) });
        pl.at_arrival = now;
    }

    /// Ligne de la saison en cours (ou qui s'achève) d'un joueur.
    pub fn season_line(&self, p: PlayerIdx) -> SeasonLine {
        let pl = &self.players[p];
        let day = WorldDay(self.day);
        let club = pl.club.map(|c| &self.clubs[c]);
        let mut spells = pl.spells.clone();
        if let Some(c) = club {
            spells.push(Spell { club: c.name.clone(), club_uid: c.uid.clone(), apps: pl.stats.apps.saturating_sub(pl.at_arrival.0), goals: pl.stats.goals.saturating_sub(pl.at_arrival.1), assists: pl.stats.assists.saturating_sub(pl.at_arrival.2) });
        }
        // Les récompenses individuelles sont relues dans leur historique, car elles sont remises après la clôture de la saison.
        let titles: Vec<String> = pl.titles.iter().filter(|t| t.0 == self.season).map(|t| t.1.clone()).collect();
        SeasonLine {
            uid: pl.uid.clone(), season: self.season,
            club: club.map(|c| c.name.clone()).unwrap_or_else(|| "Sans club".into()), club_uid: club.map(|c| c.uid.clone()).unwrap_or_default(),
            division: club.map(|c| if c.country == "MIR" { self.division_name(&c.division) } else { self.country_name(pl.club.unwrap()) }).unwrap_or_default(),
            team: pl.team, pos: pl.pos.label().into(), profile: pl.profile.clone(), age: pl.age(day),
            gen_start: if pl.start.0 > 0 { pl.start.0 } else { pl.gen() }, gen_end: pl.gen(), potential: pl.potential, attrs: pl.attrs,
            value_start: if pl.start.1 > 0 { pl.start.1 } else { self.market_value(p) }, value_end: self.market_value(p), wage: pl.wage,
            apps: pl.stats.apps, goals: pl.stats.goals, assists: pl.stats.assists, clean_sheets: pl.stats.clean_sheets,
            yellows: pl.stats.yellows, reds: pl.stats.reds, rating: pl.avg_rating() as f32,
            caps: pl.caps_season.0, intl_goals: pl.caps_season.1, spells, titles,
        }
    }

    /// Fin de saison : archive la ligne de chaque joueur en activité.
    pub(crate) fn archive_players(&mut self) {
        let v: Vec<SeasonLine> = (0..self.players.len()).filter(|&p| !self.players[p].retired).map(|p| self.season_line(p)).collect();
        self.outbox.seasons.extend(v);
    }

    /// Nouvelle saison : remet les compteurs de saison à zéro et fixe les références de départ.
    pub(crate) fn mark_season_start(&mut self) {
        for p in 0..self.players.len() {
            if self.players[p].retired {
                continue;
            }
            let v = (self.players[p].gen(), self.market_value(p));
            let pl = &mut self.players[p];
            pl.start = v;
            pl.spells.clear();
            pl.at_arrival = (0, 0, 0);
            pl.caps_season = (0, 0);
        }
    }

    pub(crate) fn title(&mut self, c: ClubIdx, t: &str) {
        let s = self.season;
        if self.clubs[c].honours.iter().any(|h| h.0 == s && h.1 == t) {
            return;
        }
        self.clubs[c].honours.push((s, t.into()));
        for p in self.squad(c) {
            self.players[p].titles.push((s, t.into()));
        }
    }

    /// Complète le monde (nouvelle partie ou partie d'une version antérieure). Sans effet si déjà fait.
    pub fn upgrade(&mut self) {
        self.purge_ballon();
        if self.version >= VERSION {
            self.tune_v13();
            return;
        }
        let fresh = self.version == 1;
        let file: OFile = serde_json::from_str(OSIRIS).expect("données Osiris valides");
        let norm = fws_rules::pyramid::normalize;
        let by: BTreeMap<String, &OClub> = file.clubs.iter().map(|c| (norm(&c.name), c)).collect();
        for c in 0..self.clubs.len() {
            if self.clubs[c].country != "MIR" {
                continue;
            }
            // Fin des centimes : le solde est ramené à l'euro, l'écart est inscrit au journal.
            let gap = round_eur(self.clubs[c].balance) - self.clubs[c].balance;
            if gap != 0 {
                self.clubs[c].balance += gap;
                self.outbox.ledger.push(LedgerEntry { day: self.day, club: c, amount: gap, kind: "arrondi".into(), label: "Arrondi à l'euro".into() });
            }
            let o = by.get(&norm(&self.clubs[c].name)).copied().filter(|_| self.clubs[c].provenance == Provenance::Official);
            if let Some(o) = o {
                self.clubs[c].philosophy = o.philosophy.clone();
                self.clubs[c].tactics = std::iter::once(&o.tactic).chain(&o.others).filter_map(|t| tactics::canonical(t)).map(String::from).collect();
                if fresh && o.budget > 0 {
                    self.clubs[c].balance = o.budget * 100;
                }
            }
            self.init_debt(c, o.map(|o| o.debt).unwrap_or(0));
        }
        self.add_fictional_clubs();
        for p in 0..self.players.len() {
            let mut rng = WorldSeed(self.seed).stream(&format!("profile/{}", self.players[p].uid));
            let generated = self.players[p].provenance == Provenance::Generated;
            let pos = self.players[p].pos;
            if self.players[p].profile.is_empty() {
                if fresh && generated {
                    let c: Vec<&tactics::Profile> = tactics::PROFILES.iter().filter(|x| x.pos.contains(&pos)).collect();
                    let pr = c[rng.below(c.len() as u64) as usize];
                    tactics::apply_profile(pos, &mut self.players[p].attrs, pr);
                    tactics::vary(pos, &mut self.players[p].attrs, &mut rng);
                    self.players[p].profile = pr.name.into();
                } else {
                    self.players[p].profile = tactics::deduce_profile(pos, &self.players[p].attrs).into();
                }
            }
            if self.players[p].alt.is_empty() {
                let alt: Vec<Pos> = file.alt.get(&self.players[p].uid).map(|v| v.iter().filter_map(|x| Pos::parse(x)).filter(|x| *x != pos).collect()).unwrap_or_default();
                self.players[p].alt = if alt.is_empty() { tactics::secondary(pos, &self.players[p].profile, rng.next_u64() % 1000) } else { alt };
            }
            let pot = self.players[p].potential.max(self.players[p].gen());
            self.players[p].potential = pot;
            self.players[p].wage = round_eur(self.players[p].wage);
        }
        if fresh {
            self.rebalance_positions();
        }
        self.init_nations();
        self.default_mandates();
        for i in 0..self.players.len() {
            if self.players[i].start.0 == 0 {
                self.players[i].start = (self.players[i].gen(), self.market_value(i));
            }
        }
        self.choose_formations();
        for d in self.deals.iter_mut() {
            for v in [&mut d.fee, &mut d.bonus, &mut d.ask, &mut d.wage, &mut d.signing, &mut d.perf_bonus, &mut d.want_wage] {
                *v = round_eur(*v);
            }
        }
        self.tune_v13();
        let old_save = self.version == 0;
        self.version = VERSION;
        if old_save {
            // Partie existante : si la saison n'a pas commencé, le nouveau calendrier est appliqué ; sinon il le sera la saison prochaine.
            let started = self.fixtures.iter().any(|f| f.result.is_some());
            if !started && self.proposed.is_none() {
                for e in self.euro.clone() {
                    let prize = crate::params::EURO_PRIZE[e.cup as usize].0;
                    for c in e.clubs {
                        self.pay(c, -prize * 100, "primes_europe", "Nouveau tirage : prime de participation reprise");
                    }
                }
                self.schedule_season();
            }
            self.send_mail(&["president", "mfa", "sporting_director", "coach", "efl_manager"], None, "Administratif", "Mise à jour du jeu", if started { "Les dettes, profils de joueurs, sélections et dossiers sont actifs dès maintenant. Les coupes d'Europe à 36 clubs et les compétitions de sélections commenceront la saison prochaine, car la saison actuelle est déjà entamée." } else { "Le calendrier a été refait : coupes d'Europe à 36 clubs, compétitions de sélections et SuperCoupe de fin de saison." }, vec![]);
        }
    }

    /// Le « Ballon d'Or de Miréva » n'existe plus : cérémonies, palmarès et messages en sont débarrassés.
    fn purge_ballon(&mut self) {
        // Le Ballon d'Or mondial (V0.12) n'est pas concerné.
        let is = |s: &str| s.contains("Ballon d'Or") && !s.contains(crate::club_life::BALLON);
        if let Some(c) = self.ceremony.as_mut() {
            c.awards.retain(|a| a.key != "ballon" && !is(&a.name));
        }
        self.award_history.retain(|a| !is(&a.award));
        self.mails.retain(|m| !is(&m.subject) && !is(&m.body));
        for p in self.players.iter_mut() {
            p.titles.retain(|t| !is(&t.1));
        }
    }

    /// Nouvelle partie : les effectifs fournis comptent trois avants-centres pour un seul ailier par côté.
    /// Le troisième (et suivants) devient ailier ; le changement est inscrit dans la fiche du joueur, son GEN est conservé.
    fn rebalance_positions(&mut self) {
        let mut by: BTreeMap<ClubIdx, Vec<PlayerIdx>> = BTreeMap::new();
        for (i, p) in self.players.iter().enumerate() {
            if let (Some(c), 0) = (p.club, p.team) {
                if self.clubs[c].kind == 0 {
                    by.entry(c).or_default().push(i);
                }
            }
        }
        for (_, sq) in by {
            let mut bu: Vec<PlayerIdx> = sq.iter().copied().filter(|&p| self.players[p].pos == Pos::BU && !self.players[p].uid.starts_with("CAREER") && !self.players[p].uid.starts_with(crate::kings::PREFIX)).collect();
            bu.sort_by_key(|&p| (std::cmp::Reverse(self.players[p].gen()), self.players[p].uid.clone()));
            for &p in bu.iter().skip(2) {
                let n = |x: Pos| sq.iter().filter(|&&q| self.players[q].pos == x).count();
                let to = if n(Pos::AG) < n(Pos::AD) { Pos::AG } else { Pos::AD };
                if n(to) >= 3 {
                    continue;
                }
                self.change_position(p, to);
            }
        }
    }

    /// Change le poste principal en conservant le GEN ; l'ancien poste reste un poste secondaire.
    pub(crate) fn change_position(&mut self, p: PlayerIdx, to: Pos) {
        let season = self.season;
        let pl = &mut self.players[p];
        let (from, gen) = (pl.pos, pl.gen() as i32);
        pl.pos = to;
        for _ in 0..4 {
            let d = gen - pl.gen() as i32;
            if d == 0 { break; }
            for a in pl.attrs.iter_mut() { *a = (*a as i32 + d).clamp(10, 97) as u8; }
        }
        pl.alt.retain(|x| *x != to && *x != from);
        pl.alt.insert(0, from);
        pl.profile = tactics::deduce_profile(to, &pl.attrs).into();
        pl.potential = pl.potential.max(pl.gen());
        pl.pos_changes.push((season, from, to));
    }

    /// Reconversions de carrière : un joueur de 27 à 32 ans peut glisser vers son poste secondaire en début de saison.
    pub(crate) fn career_position_changes(&mut self) {
        let mut rng = WorldSeed(self.seed).stream(&format!("positions/{}", self.season));
        for p in 0..self.players.len() {
            let pl = &self.players[p];
            if pl.retired || pl.team != 0 || pl.alt.is_empty() || pl.pos == Pos::G || pl.edited {
                continue;
            }
            let age = pl.age(WorldDay(self.day));
            if (27..=32).contains(&age) && rng.below(100) < 2 {
                let to = pl.alt[0];
                self.change_position(p, to);
            }
        }
    }

    /// Joueur généré avec un profil appliqué (nouvelles générations).
    pub(crate) fn with_profile(&self, mut p: Player) -> Player {
        let mut rng = WorldSeed(self.seed).stream(&format!("profile/{}", p.uid));
        let c: Vec<&tactics::Profile> = tactics::PROFILES.iter().filter(|x| x.pos.contains(&p.pos)).collect();
        let pr = c[rng.below(c.len() as u64) as usize];
        tactics::apply_profile(p.pos, &mut p.attrs, pr);
        tactics::vary(p.pos, &mut p.attrs, &mut rng);
        p.profile = pr.name.into();
        p.alt = tactics::secondary(p.pos, pr.name, rng.next_u64() % 1000);
        p.potential = p.potential.max(p.gen());
        p.start = (p.gen(), 0);
        p
    }

    /// Poste d'un nouveau joueur selon les besoins de l'effectif (référence : `foreign::BALANCED`).
    pub(crate) fn needed_pos(&self, squad: &[PlayerIdx]) -> Pos {
        let count = |x: Pos| squad.iter().filter(|&&p| self.players[p].pos == x).count() as i32;
        Pos::ALL.iter().copied().max_by_key(|&x| (crate::foreign::BALANCED.iter().filter(|&&b| b == x).count() as i32 - count(x), (x == Pos::G) as u8)).unwrap_or(Pos::MC)
    }
}
