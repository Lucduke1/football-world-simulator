//! Récompenses de fin de saison (V0.9) : le jeu établit les nominés à partir des statistiques réelles,
//! le Directeur de la MFA choisit les lauréats ; les résultats sont conservés dans l'historique.

use crate::generate::LEVEL_VALUE;
use crate::model::*;
use crate::world::World;
use fws_core::WorldDay;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Nominee {
    pub name: String,
    pub club: String,
    pub club_uid: String,
    pub player_uid: Option<String>,
    pub pos: String,
    pub gen: u8,
    pub stats: String,
    pub reason: String,
    pub score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Award {
    pub key: String,
    pub name: String,
    /// « joueur », « entraîneur », « club » ou « équipe ».
    pub kind: String,
    pub nominees: Vec<Nominee>,
    pub winner: Option<usize>,
    pub by_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ceremony {
    pub season: i32,
    pub awards: Vec<Award>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AwardRecord {
    pub season: i32,
    pub award: String,
    pub winner: String,
    pub club: String,
    pub club_uid: String,
    pub player_uid: Option<String>,
    pub by_default: bool,
}

struct Row {
    p: PlayerIdx,
    score: f64,
    age: i32,
    line: u8,
    lvl: u8,
}

impl World {
    /// Prépare la cérémonie à partir des statistiques de la saison qui s'achève.
    pub fn prepare_ceremony(&mut self) {
        // Une cérémonie précédente restée sans décision est attribuée par défaut au premier nominé.
        if let Some(old) = self.ceremony.take() {
            self.finalize_ceremony(old, true);
        }
        let mut tables: BTreeMap<(String, String), Vec<StandingRow>> = BTreeMap::new();
        for c in 0..self.clubs.len() {
            if self.clubs[c].country == "MIR" {
                let k = (self.clubs[c].division.clone(), self.clubs[c].group.clone());
                if !tables.contains_key(&k) {
                    let t = self.standings(&k.0, &k.1);
                    tables.insert(k, t);
                }
            }
        }
        // (rang, effectif de la poule, points par match) de chaque club.
        let mut club_perf: BTreeMap<ClubIdx, (usize, usize, f64)> = BTreeMap::new();
        for t in tables.values() {
            for (i, r) in t.iter().enumerate() {
                club_perf.insert(r.club, (i + 1, t.len(), r.points as f64 / r.played.max(1) as f64));
            }
        }
        let end = WorldDay(self.day);
        let mut rows: Vec<Row> = vec![];
        for p in 0..self.players.len() {
            let pl = &self.players[p];
            let Some(c) = pl.club else { continue };
            if pl.team != 0 || pl.retired || pl.stats.apps < 8 || self.clubs[c].country != "MIR" {
                continue;
            }
            let lvl = self.level(c);
            let (rank, n, _) = club_perf.get(&c).copied().unwrap_or((1, 1, 1.0));
            let s = &pl.stats;
            let line = pl.pos.line();
            let output = match line {
                0 => s.clean_sheets as f64 * 1.0,
                1 => s.goals as f64 * 3.0 + s.assists as f64 * 2.0 + s.clean_sheets as f64 * 0.4,
                2 => s.goals as f64 * 2.0 + s.assists as f64 * 1.5,
                _ => s.goals as f64 * 1.5 + s.assists as f64 * 1.0,
            };
            let regular = (s.apps as f64 / 38.0).min(1.0).sqrt();
            let team = (n - rank) as f64 / n as f64 * 8.0 + if rank == 1 { 5.0 } else { 0.0 };
            let level = 0.4 + 0.6 * LEVEL_VALUE[lvl as usize].min(1.0);
            let score = ((pl.avg_rating() - 5.0).max(0.0) * 10.0 * regular + output + team) * level;
            rows.push(Row { p, score, age: pl.age(end), line, lvl });
        }
        let ps = |this: &World, r: &Row| -> Nominee {
            let pl = &this.players[r.p];
            let c = pl.club.unwrap();
            let s = &pl.stats;
            let mut parts = vec![format!("note {:.2}", pl.avg_rating()), format!("{} match(s)", s.apps)];
            if s.goals > 0 { parts.push(format!("{} but(s)", s.goals)); }
            if s.assists > 0 { parts.push(format!("{} passe(s) décisive(s)", s.assists)); }
            if r.line <= 1 && s.clean_sheets > 0 { parts.push(format!("{} clean sheet(s)", s.clean_sheets)); }
            let (rank, n, _) = club_perf.get(&c).copied().unwrap_or((1, 1, 1.0));
            Nominee {
                name: pl.name.clone(), club: this.clubs[c].name.clone(), club_uid: this.clubs[c].uid.clone(), player_uid: Some(pl.uid.clone()),
                pos: pl.pos.label().into(), gen: pl.gen(), stats: parts.join(", "),
                reason: format!("{} sur {} en {} ; niveau de compétition {}.", if rank == 1 { "Champion".to_string() } else { format!("{rank}e") }, n, this.division_name(&this.clubs[c].division), r.lvl),
                score: r.score,
            }
        };
        let top = |this: &World, f: &dyn Fn(&Row) -> bool, key: &dyn Fn(&Row) -> f64, n: usize| -> Vec<Nominee> {
            let mut v: Vec<&Row> = rows.iter().filter(|r| f(r)).collect();
            v.sort_by(|a, b| key(b).partial_cmp(&key(a)).unwrap().then(this.players[a.p].uid.cmp(&this.players[b.p].uid)));
            v.into_iter().take(n).map(|r| ps(this, r)).collect()
        };
        let mut awards: Vec<Award> = vec![];
        let mut add = |key: &str, name: &str, kind: &str, nominees: Vec<Nominee>| {
            if !nominees.is_empty() {
                awards.push(Award { key: key.into(), name: name.into(), kind: kind.into(), nominees, winner: None, by_default: false });
            }
        };
        add("ballon", "Ballon d'Or de Miréva", "joueur", top(self, &|_| true, &|r| r.score, 6));
        add("meilleur", "Meilleur joueur de la saison", "joueur", top(self, &|r| r.lvl == 1, &|r| r.score, 5));
        add("jeune", "Meilleur jeune joueur", "joueur", top(self, &|r| r.age <= 21, &|r| r.score, 5));
        add("gardien", "Meilleur gardien", "joueur", top(self, &|r| r.line == 0, &|r| r.score, 5));
        add("defenseur", "Meilleur défenseur", "joueur", top(self, &|r| r.line == 1, &|r| r.score, 5));
        add("milieu", "Meilleur milieu", "joueur", top(self, &|r| r.line == 2, &|r| r.score, 5));
        add("attaquant", "Meilleur attaquant", "joueur", top(self, &|r| r.line == 3, &|r| r.score, 5));
        let goals = |this: &World, r: &Row| this.players[r.p].stats.goals as f64 * 100.0 + this.players[r.p].avg_rating();
        let assists = |this: &World, r: &Row| this.players[r.p].stats.assists as f64 * 100.0 + this.players[r.p].avg_rating();
        {
            let me: &World = self;
            let mut g: Vec<&Row> = rows.iter().collect();
            g.sort_by(|a, b| goals(me, b).partial_cmp(&goals(me, a)).unwrap().then(me.players[a.p].uid.cmp(&me.players[b.p].uid)));
            let scorers: Vec<Nominee> = g.into_iter().take(5).map(|r| ps(me, r)).collect();
            let mut a: Vec<&Row> = rows.iter().collect();
            a.sort_by(|x, y| assists(me, y).partial_cmp(&assists(me, x)).unwrap().then(me.players[x.p].uid.cmp(&me.players[y.p].uid)));
            let passers: Vec<Nominee> = a.into_iter().take(5).map(|r| ps(me, r)).collect();
            add("buteur", "Meilleur buteur", "joueur", scorers);
            add("passeur", "Meilleur passeur", "joueur", passers);
        }
        let revelation = |this: &World, r: &Row| r.score - this.players[r.p].gen() as f64 * 0.25;
        {
            let me: &World = self;
            let mut v: Vec<&Row> = rows.iter().filter(|r| r.age <= 23).collect();
            v.sort_by(|a, b| revelation(me, b).partial_cmp(&revelation(me, a)).unwrap().then(me.players[a.p].uid.cmp(&me.players[b.p].uid)));
            let nom: Vec<Nominee> = v.into_iter().take(5).map(|r| ps(me, r)).collect();
            add("revelation", "Révélation de la saison", "joueur", nom);
        }
        // Clubs et entraîneurs : points par match pondérés par le niveau, bonus au titre et à la sur-performance.
        let mut clubs: Vec<(ClubIdx, f64, String)> = club_perf
            .iter()
            .map(|(&c, &(rank, n, ppm))| {
                let lvl = self.level(c);
                let level = 0.4 + 0.6 * LEVEL_VALUE[lvl as usize].min(1.0);
                let rep_rank = (self.clubs[c].reputation as f64 / 100.0 * n as f64).max(1.0);
                let over = (n as f64 - rep_rank) - (n - rank) as f64; // attendu - réel : négatif = surperformance
                let s = (ppm * 20.0 + if rank == 1 { 8.0 } else { 0.0 } - over * 0.4) * level;
                (c, s, format!("{} sur {}, {:.2} pts/match, {}", if rank == 1 { "champion".to_string() } else { format!("{rank}e") }, n, ppm, self.division_name(&self.clubs[c].division)))
            })
            .collect();
        clubs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
        let cn = |this: &World, c: ClubIdx, s: f64, why: &str, coach: bool| Nominee {
            name: if coach { this.clubs[c].coach.name.clone() } else { this.clubs[c].name.clone() },
            club: this.clubs[c].name.clone(), club_uid: this.clubs[c].uid.clone(), player_uid: None,
            pos: if coach { "Entraîneur".into() } else { "Club".into() }, gen: this.clubs[c].coach.quality, stats: why.into(), reason: why.into(), score: s,
        };
        let coaches: Vec<Nominee> = clubs.iter().take(5).map(|(c, s, w)| cn(self, *c, *s, w, true)).collect();
        let best_clubs: Vec<Nominee> = clubs.iter().take(5).map(|(c, s, w)| cn(self, *c, *s, w, false)).collect();
        add("entraineur", "Entraîneur de l'année", "entraîneur", coaches);
        add("club", "Meilleur club de la saison", "club", best_clubs);
        // Équipe de l'année : trois compositions proposées (le Directeur choisit).
        let mut xi_options: Vec<Nominee> = vec![];
        for f in ["4-3-3", "4-4-2", "3-5-2"] {
            let [d, m, a] = formation_lines(f);
            let take = |line: u8, k: usize| -> Vec<usize> {
                let mut v: Vec<usize> = (0..rows.len()).filter(|&i| rows[i].line == line).collect();
                v.sort_by(|&a, &b| rows[b].score.partial_cmp(&rows[a].score).unwrap().then(self.players[rows[a].p].uid.cmp(&self.players[rows[b].p].uid)));
                v.truncate(k);
                v
            };
            let mut picked: Vec<usize> = vec![];
            picked.extend(take(0, 1));
            picked.extend(take(1, d));
            picked.extend(take(2, m));
            picked.extend(take(3, a));
            if picked.len() == 11 {
                let names: Vec<String> = picked.iter().map(|&i| format!("{} ({})", self.players[rows[i].p].name, self.clubs[self.players[rows[i].p].club.unwrap()].name)).collect();
                let total: f64 = picked.iter().map(|&i| rows[i].score).sum();
                xi_options.push(Nominee { name: format!("Équipe type en {f}"), club: String::new(), club_uid: String::new(), player_uid: None, pos: f.into(), gen: (picked.iter().map(|&i| self.players[rows[i].p].gen() as u32).sum::<u32>() / 11) as u8, stats: names.join(", "), reason: format!("Onze meilleurs scores de la saison selon le dispositif {f}."), score: total });
            }
        }
        add("equipe", "Équipe de l'année", "équipe", xi_options);
        let season = self.season;
        let n = awards.len();
        self.ceremony = Some(Ceremony { season, awards });
        if n > 0 {
            self.send_mail(&["mfa"], None, "Récompenses", &format!("Cérémonie des récompenses {season}"), &format!("{n} récompenses sont prêtes : les nominés ont été établis d'après les statistiques de la saison. Choisissez les lauréats."), vec![crate::deals::MailAct { label: "Ouvrir les récompenses".into(), kind: "page".into(), arg: "mfa".into() }]);
        }
    }

    /// Le Directeur de la MFA désigne le lauréat d'une récompense.
    pub fn award_winner(&mut self, key: &str, idx: usize) -> Result<String, String> {
        let cer = self.ceremony.as_mut().ok_or("aucune cérémonie en cours")?;
        let a = cer.awards.iter_mut().find(|a| a.key == key).ok_or("récompense inconnue")?;
        if a.winner.is_some() {
            return Err("lauréat déjà enregistré".into());
        }
        if idx >= a.nominees.len() {
            return Err("nominé inconnu".into());
        }
        a.winner = Some(idx);
        let (name, award, season) = (a.nominees[idx].name.clone(), a.name.clone(), cer.season);
        let done = cer.awards.iter().all(|a| a.winner.is_some());
        let msg = format!("{award} {season} : {name}.");
        if done {
            if let Some(c) = self.ceremony.take() {
                self.finalize_ceremony(c, false);
            }
        } else {
            self.record_award(season, key, false);
        }
        Ok(msg)
    }

    fn record_award(&mut self, season: i32, key: &str, by_default: bool) {
        let Some(cer) = self.ceremony.as_ref() else { return };
        self.record_from(cer.clone(), season, key, by_default);
    }

    fn record_from(&mut self, cer: Ceremony, season: i32, key: &str, by_default: bool) {
        let Some(a) = cer.awards.iter().find(|a| a.key == key) else { return };
        let Some(w) = a.winner else { return };
        if self.award_history.iter().any(|r| r.season == season && r.award == a.name) {
            return;
        }
        let n = &a.nominees[w];
        self.award_history.push(AwardRecord { season, award: a.name.clone(), winner: n.name.clone(), club: n.club.clone(), club_uid: n.club_uid.clone(), player_uid: n.player_uid.clone(), by_default });
        self.news("Récompenses", &format!("{} : {}", a.name, n.name), &format!("{} — saison {season}.", if n.club.is_empty() { n.stats.clone() } else { n.club.clone() }));
    }

    fn finalize_ceremony(&mut self, mut cer: Ceremony, by_default: bool) {
        for a in cer.awards.iter_mut() {
            if a.winner.is_none() {
                a.winner = Some(0);
                a.by_default = true;
            }
        }
        let season = cer.season;
        let keys: Vec<String> = cer.awards.iter().map(|a| a.key.clone()).collect();
        for k in keys {
            let bd = cer.awards.iter().find(|a| a.key == k).map(|a| a.by_default).unwrap_or(false) || by_default;
            self.record_from(cer.clone(), season, &k, bd);
        }
    }
}
