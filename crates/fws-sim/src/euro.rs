//! Coupes d'Europe au format réel depuis 2024 (phase de ligue unique, tirage par chapeaux, barrages, élimination directe),
//! avec 36 clubs par compétition (V0.10). Les parties commencées avant gardent leur saison en cours à 24 / 24 / 16 clubs.
use crate::model::*;
use crate::params;
use crate::schedule::{day_of, next_weekday_on_or_after, weekday};
use crate::world::World;
use fws_rng::WorldSeed;
use serde::{Deserialize, Serialize};

pub const NAMES: [&str; 3] = ["Ligue des Champions", "Europa League", "Conférence League"];

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EuroCup {
    pub cup: u8,
    pub season: i32,
    pub clubs: Vec<ClubIdx>,
    /// Qualifiés directs pour le tour suivant la phase de ligue.
    pub direct: Vec<ClubIdx>,
    pub stage: u8,
    pub winner: Option<ClubIdx>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EuroRow {
    pub club: ClubIdx,
    pub played: u8,
    pub won: u8,
    pub drawn: u8,
    pub lost: u8,
    pub gf: u16,
    pub ga: u16,
    pub points: u16,
}

/// Jours de la phase de ligue (semaines de septembre à janvier) et des tours suivants.
fn league_weeks(year: i32) -> [i64; 8] {
    [(9, 16), (9, 30), (10, 21), (11, 4), (11, 25), (12, 9), (1, 20), (1, 27)].map(|(m, d)| day_of(if m < 7 { year + 1 } else { year }, m, d))
}
fn ko_weeks(year: i32) -> [(i64, i64); 4] {
    [((2, 15), (2, 22)), ((3, 8), (3, 15)), ((4, 5), (4, 12)), ((4, 26), (5, 3))].map(|((m1, d1), (m2, d2))| (day_of(year + 1, m1, d1), day_of(year + 1, m2, d2)))
}
fn final_day(year: i32, cup: u8) -> i64 {
    crate::schedule::season_dates(year).euro_finals[cup as usize]
}
/// Mardi pour la Ligue des Champions, jeudi pour les deux autres.
fn on_day(cup: u8, week_day: i64) -> i64 {
    next_weekday_on_or_after(week_day - weekday(week_day), if cup == 0 { 1 } else { 3 })
}

impl World {
    pub fn is_foreign(&self, c: ClubIdx) -> bool {
        self.clubs[c].country != "MIR"
    }

    /// Nom du pays d'un club ou d'une sélection.
    pub fn country_name(&self, c: ClubIdx) -> String {
        let cl = &self.clubs[c];
        if cl.country == "MIR" {
            return "Miréva".into();
        }
        match crate::foreign::CLUBS.iter().find(|x| x.0 == cl.country) {
            Some(x) if self.is_fictional(c) => x.1.into(),
            _ => cl.city.clone(),
        }
    }

    /// Club fictif d'un pays européen ajouté en V0.10.
    pub fn is_fictional(&self, c: ClubIdx) -> bool {
        self.clubs[c].uid.starts_with("EUF-")
    }

    fn strength(&self, c: ClubIdx) -> i32 {
        let mut g: Vec<i32> = self.squad(c).iter().map(|&p| self.players[p].gen() as i32).collect();
        g.sort_unstable_by(|a, b| b.cmp(a));
        g.iter().take(16).sum::<i32>() / g.len().clamp(1, 16) as i32
    }

    /// Engagés de la saison et tirage de la phase de ligue.
    pub fn euro_setup(&mut self) {
        self.remember_euro_winners();
        self.euro.clear();
        let foreign: Vec<ClubIdx> = {
            let mut f: Vec<ClubIdx> = (0..self.clubs.len()).filter(|&c| self.is_foreign(c) && self.clubs[c].kind == 0).collect();
            f.sort_by_key(|&c| (std::cmp::Reverse(self.strength(c)), self.clubs[c].uid.clone()));
            f
        };
        if foreign.is_empty() {
            return;
        }
        let mir: Vec<Vec<ClubIdx>> = if self.season == 2027 || self.euro_next.len() != 3 {
            params::EURO_2027
                .iter()
                .map(|names| names.iter().filter_map(|n| self.clubs.iter().position(|c| c.name == *n && !self.is_foreign_name(c))).collect())
                .collect()
        } else {
            self.euro_next.clone()
        };
        let mut left = foreign.clone();
        for cup in 0..3u8 {
            let size = params::EURO_SIZE[cup as usize];
            let mut clubs = mir[cup as usize].clone();
            // Voie des champions : quelques clubs fictifs ont leur place en Ligue des Champions et en Europa League.
            let keep = params::EURO_CHAMPIONS_PATH.get(cup as usize).copied().unwrap_or(0);
            let real = size.saturating_sub(clubs.len() + keep);
            let mut pick: Vec<ClubIdx> = left.iter().copied().filter(|&c| !self.is_fictional(c)).take(real).collect();
            pick.extend(left.iter().copied().filter(|&c| self.is_fictional(c)).take(keep));
            for &c in &left {
                if clubs.len() + pick.len() >= size {
                    break;
                }
                if !pick.contains(&c) {
                    pick.push(c);
                }
            }
            left.retain(|c| !pick.contains(c));
            clubs.extend(pick);
            if clubs.len() < 8 || clubs.len() % 4 != 0 {
                clubs.truncate(clubs.len() / 4 * 4);
            }
            if clubs.len() < 8 {
                continue;
            }
            self.euro.push(EuroCup { cup, season: self.season, clubs: clubs.clone(), ..Default::default() });
            self.draw_league_phase(cup, clubs);
            let prize = params::EURO_PRIZE[cup as usize].0;
            for &c in &self.euro.last().unwrap().clubs.clone() {
                self.pay(c, prize * 100, "primes_europe", &format!("{} : participation", NAMES[cup as usize]));
            }
        }
        let names: Vec<String> = self.euro.iter().map(|e| format!("{} ({} clubs)", NAMES[e.cup as usize], e.clubs.len())).collect();
        self.news("Compétitions", "Tirage des coupes d'Europe", &names.join(" · "));
    }

    fn is_foreign_name(&self, c: &Club) -> bool {
        c.country != "MIR"
    }

    /// Phase de ligue : 4 chapeaux selon la force ; deux adversaires par chapeau (Ligue des Champions, Europa League)
    /// ou deux adversaires dans chacun des trois autres chapeaux (Conférence League). Jamais deux clubs du même pays.
    /// Chaque journée est un appariement complet : chaque club joue une fois.
    fn draw_league_phase(&mut self, cup: u8, mut clubs: Vec<ClubIdx>) {
        let mut rng = WorldSeed(self.seed).stream(&format!("euro/{}/{}", self.season, cup));
        clubs.sort_by_key(|&c| (std::cmp::Reverse(self.strength(c)), self.clubs[c].uid.clone()));
        let k = clubs.len() / 4;
        let pots: Vec<Vec<ClubIdx>> = clubs.chunks(k).map(|c| c.to_vec()).collect();
        let own_pot = cup != 2;
        let mut days: Vec<Vec<(ClubIdx, ClubIdx)>> = vec![];
        let country = |w: &World, c: ClubIdx| w.clubs[c].country.clone();
        // Appariements entre chapeaux : (0,1)+(2,3), (0,2)+(1,3), (0,3)+(1,2), deux journées chacun.
        for pairs in [[(0, 1), (2, 3)], [(0, 2), (1, 3)], [(0, 3), (1, 2)]] {
            let mut d1 = vec![];
            let mut d2 = vec![];
            for (p, q) in pairs {
                let (a, b) = (&pots[p], &pots[q]);
                let mut best: Option<(Vec<usize>, Vec<usize>)> = None;
                for attempt in 0..4000 {
                    let mut s1: Vec<usize> = (0..k).collect();
                    let mut s2: Vec<usize> = (0..k).collect();
                    rng.shuffle(&mut s1);
                    rng.shuffle(&mut s2);
                    let ok_pair = (0..k).all(|i| s1[i] != s2[i]);
                    let ok_country = attempt > 3000 || (0..k).all(|i| country(self, a[i]) != country(self, b[s1[i]]) && country(self, a[i]) != country(self, b[s2[i]]));
                    if ok_pair && ok_country {
                        best = Some((s1, s2));
                        break;
                    }
                }
                let (s1, s2) = best.unwrap_or_else(|| ((0..k).collect(), (0..k).map(|i| (i + 1) % k).collect()));
                for i in 0..k {
                    d1.push((a[i], b[s1[i]]));
                    d2.push((b[s2[i]], a[i]));
                }
            }
            days.push(d1);
            days.push(d2);
        }
        if own_pot {
            // Deux journées à l'intérieur du chapeau. Avec 9 clubs par chapeau, le club restant rencontre celui d'un autre chapeau.
            let mut met: std::collections::BTreeSet<(ClubIdx, ClubIdx)> = days.iter().flatten().flat_map(|&(a, b)| [(a, b), (b, a)]).collect();
            let mut homes: std::collections::BTreeMap<ClubIdx, i32> = Default::default();
            for (h, a) in days.iter().flatten() {
                *homes.entry(*h).or_default() += 1;
                *homes.entry(*a).or_default() -= 1;
            }
            for cross in [[(0usize, 1usize), (2, 3)], [(0, 2), (1, 3)]] {
                let mut best: Vec<(ClubIdx, ClubIdx)> = vec![];
                let mut best_bad = usize::MAX;
                for _ in 0..6000 {
                    let mut m: Vec<(ClubIdx, ClubIdx)> = vec![];
                    let mut left: Vec<ClubIdx> = vec![];
                    for pot in &pots {
                        let mut o = pot.clone();
                        rng.shuffle(&mut o);
                        // Glouton : chaque club prend le premier adversaire permis encore libre.
                        while let Some(a) = o.pop() {
                            match o.iter().rposition(|&b| !met.contains(&(a, b)) && country(self, a) != country(self, b)) {
                                Some(i) => m.push((a, o.remove(i))),
                                None => left.push(a),
                            }
                        }
                    }
                    if left.len() == 4 && k % 2 == 1 {
                        for (x, y) in cross {
                            m.push((left[x], left[y]));
                        }
                    } else {
                        for p in left.chunks(2).filter(|p| p.len() == 2) {
                            m.push((p[0], p[1]));
                        }
                    }
                    let bad = m.iter().filter(|&&(a, b)| met.contains(&(a, b))).count() * 100 + m.iter().filter(|&&(a, b)| country(self, a) == country(self, b)).count();
                    if m.len() == clubs.len() / 2 && bad < best_bad {
                        best_bad = bad;
                        best = m;
                        if bad == 0 {
                            break;
                        }
                    }
                }
                for m in best.iter_mut() {
                    if homes.get(&m.0) > homes.get(&m.1) {
                        *m = (m.1, m.0);
                    }
                    *homes.entry(m.0).or_default() += 1;
                    *homes.entry(m.1).or_default() -= 1;
                    met.insert(*m);
                    met.insert((m.1, m.0));
                }
                days.push(best);
            }
        }
        rng.shuffle(&mut days);
        let weeks = league_weeks(self.season);
        for (md, matches) in days.into_iter().enumerate() {
            let d = on_day(cup, weeks[md]);
            for (h, a) in matches {
                self.euro_fixture(d, Competition::Euro { cup, stage: 0, leg: 1, md: md as u8 + 1 }, h, a, None);
            }
        }
    }

    /// Ajoute un match européen ; décale d'un jour si l'un des clubs joue déjà ce jour-là.
    fn euro_fixture(&mut self, mut d: i64, comp: Competition, h: ClubIdx, a: ClubIdx, tie: Option<u32>) -> u32 {
        for _ in 0..3 {
            if !self.fixtures.iter().any(|f| f.day == d && [f.home, f.away].iter().any(|&c| c == h || c == a)) {
                break;
            }
            d += 1;
        }
        self.add_fixture(d, comp, h, a, tie)
    }

    pub fn euro_table(&self, cup: u8) -> Vec<EuroRow> {
        let Some(e) = self.euro.iter().find(|e| e.cup == cup) else { return vec![] };
        let mut rows: Vec<EuroRow> = e.clubs.iter().map(|&c| EuroRow { club: c, played: 0, won: 0, drawn: 0, lost: 0, gf: 0, ga: 0, points: 0 }).collect();
        for f in &self.fixtures {
            let (Competition::Euro { cup: c, stage: 0, .. }, Some(r)) = (&f.comp, &f.result) else { continue };
            if *c != cup {
                continue;
            }
            for (club, gf, ga) in [(f.home, r.hg, r.ag), (f.away, r.ag, r.hg)] {
                if let Some(row) = rows.iter_mut().find(|x| x.club == club) {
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
                        _ => row.lost += 1,
                    }
                }
            }
        }
        rows.sort_by_key(|r| (std::cmp::Reverse(r.points), std::cmp::Reverse(r.gf as i32 - r.ga as i32), std::cmp::Reverse(r.gf), self.clubs[r.club].uid.clone()));
        rows
    }

    fn stage_done(&self, cup: u8, stage: u8) -> bool {
        let mut any = false;
        for f in &self.fixtures {
            if let Competition::Euro { cup: c, stage: s, .. } = f.comp {
                if c == cup && s == stage {
                    any = true;
                    if f.result.is_none() {
                        return false;
                    }
                }
            }
        }
        any
    }

    /// Vainqueurs des confrontations d'un tour (match retour ou finale).
    fn stage_winners(&self, cup: u8, stage: u8) -> Vec<(ClubIdx, ClubIdx)> {
        let mut out = vec![];
        for f in &self.fixtures {
            let Competition::Euro { cup: c, stage: s, leg, .. } = f.comp else { continue };
            if c != cup || s != stage || (stage < 5 && leg != 2) {
                continue;
            }
            let r = f.result.as_ref().unwrap();
            let (mut th, mut ta) = (r.hg as i32, r.ag as i32);
            if let Some(first) = f.tie_with.and_then(|t| self.fixtures.iter().find(|x| x.id == t)).and_then(|x| x.result.as_ref()) {
                th += first.ag as i32;
                ta += first.hg as i32;
            }
            let home = th > ta || (th == ta && r.pens.map(|(a, b)| a > b).unwrap_or(false));
            out.push(if home { (f.home, f.away) } else { (f.away, f.home) });
        }
        out
    }

    fn two_legs(&mut self, cup: u8, stage: u8, pairs: Vec<(ClubIdx, ClubIdx)>, legs: (i64, i64)) {
        // (mieux placé, adversaire) : le mieux placé reçoit au retour.
        for (seed, other) in pairs {
            let first = self.euro_fixture(on_day(cup, legs.0), Competition::Euro { cup, stage, leg: 1, md: 0 }, other, seed, None);
            let second = self.euro_fixture(on_day(cup, legs.1), Competition::Euro { cup, stage, leg: 2, md: 0 }, seed, other, Some(first));
            if let Some(f) = self.fixtures.iter_mut().find(|f| f.id == first) {
                f.tie_with = Some(second);
            }
        }
    }

    /// Passage aux tours suivants, appelé chaque soir.
    pub fn euro_tick(&mut self) {
        for i in 0..self.euro.len() {
            let (cup, stage) = (self.euro[i].cup, self.euro[i].stage);
            if stage > 5 || !self.stage_done(cup, stage) {
                continue;
            }
            let n = NAMES[cup as usize];
            let prize = params::EURO_PRIZE[cup as usize];
            let ko = ko_weeks(self.season);
            let mut rng = WorldSeed(self.seed).stream(&format!("euro/{}/{}/{}", self.season, cup, stage));
            match stage {
                0 => {
                    let table: Vec<ClubIdx> = self.euro_table(cup).iter().map(|r| r.club).collect();
                    // 36 clubs : 8 qualifiés directs, barrages de la 9e à la 24e place. (16 clubs : ancienne Conférence des parties en cours.)
                    let (direct, po_from, po_to) = if table.len() <= 16 { (4, 4, 12) } else { (8, 8, 24) };
                    // Vivier réduit : le tableau complet ne se remplit pas, on passe directement
                    // aux quarts (8 clubs) ou aux huitièmes (16 clubs) sans barrages.
                    if table.len() < po_to {
                        let keep = if table.len() >= 16 { 16 } else { 8.min(table.len()) };
                        let t: Vec<ClubIdx> = table[..keep].to_vec();
                        let pairs: Vec<(ClubIdx, ClubIdx)> = (0..keep / 2).map(|j| (t[j], t[keep - 1 - j])).collect();
                        let next = if keep >= 16 { 2 } else { 3 };
                        self.two_legs(cup, next, pairs, ko[next as usize - 1]);
                        self.euro[i].stage = next;
                        self.news("Compétitions", &format!("{n} : fin de la phase de ligue"), "Les meilleurs accèdent directement aux tours à élimination.");
                        continue;
                    }
                    self.euro[i].direct = table[..direct].to_vec();
                    let po: Vec<ClubIdx> = table[po_from..po_to.min(table.len())].to_vec();
                    let pairs: Vec<(ClubIdx, ClubIdx)> = (0..po.len() / 2).map(|j| (po[j], po[po.len() - 1 - j])).collect();
                    for &c in &po {
                        self.pay(c, prize.3[0] * 100, "primes_europe", &format!("{n} : barrages"));
                    }
                    self.two_legs(cup, 1, pairs, ko[0]);
                    self.euro[i].stage = 1;
                    let top = self.clubs[table[0]].name.clone();
                    self.news("Compétitions", &format!("{n} : fin de la phase de ligue"), &format!("{top} termine en tête. Barrages en février."));
                }
                1 => {
                    let mut winners: Vec<ClubIdx> = self.stage_winners(cup, 1).into_iter().map(|w| w.0).collect();
                    rng.shuffle(&mut winners);
                    let direct = self.euro[i].direct.clone();
                    let next = if direct.len() == 4 { 3 } else { 2 };
                    let pairs: Vec<(ClubIdx, ClubIdx)> = direct.into_iter().zip(winners).collect();
                    for &(a, b) in &pairs {
                        for c in [a, b] {
                            self.pay(c, prize.3[next as usize - 1] * 100, "primes_europe", &format!("{n} : qualification"));
                        }
                    }
                    self.two_legs(cup, next, pairs, ko[next as usize - 1]);
                    self.euro[i].stage = next;
                }
                2..=4 => {
                    let mut winners: Vec<ClubIdx> = self.stage_winners(cup, stage).into_iter().map(|w| w.0).collect();
                    rng.shuffle(&mut winners);
                    for &c in &winners {
                        self.pay(c, prize.3[stage as usize] * 100, "primes_europe", &format!("{n} : qualification"));
                    }
                    if stage == 4 {
                        if winners.len() == 2 {
                            self.euro_fixture(final_day(self.season, cup), Competition::Euro { cup, stage: 5, leg: 1, md: 0 }, winners[0], winners[1], None);
                            let (a, b) = (self.clubs[winners[0]].name.clone(), self.clubs[winners[1]].name.clone());
                            self.news("Compétitions", &format!("Finale de la {n}"), &format!("{a} – {b}."));
                        }
                    } else {
                        let pairs = winners.chunks(2).filter(|p| p.len() == 2).map(|p| (p[0], p[1])).collect();
                        self.two_legs(cup, stage + 1, pairs, ko[stage as usize]);
                    }
                    self.euro[i].stage = stage + 1;
                }
                _ => {
                    if let Some(&(w, _)) = self.stage_winners(cup, 5).first() {
                        self.euro[i].winner = Some(w);
                        self.title(w, n);
                        self.pay(w, prize.4 * 100, "primes_europe", &format!("{n} : victoire finale"));
                        let wn = self.clubs[w].name.clone();
                        self.news("Compétitions", &format!("{wn} remporte la {n}"), "Finale sur terrain neutre.");
                    }
                    self.euro[i].stage = 6;
                }
            }
        }
    }

    /// Primes de match en phase de ligue.
    pub fn euro_match_prize(&mut self, f: &Fixture) {
        let (Competition::Euro { cup, stage: 0, .. }, Some(r)) = (&f.comp, &f.result) else { return };
        let p = params::EURO_PRIZE[*cup as usize];
        let n = NAMES[*cup as usize];
        match r.hg.cmp(&r.ag) {
            std::cmp::Ordering::Greater => self.pay(f.home, p.1 * 100, "primes_europe", &format!("{n} : victoire")),
            std::cmp::Ordering::Less => self.pay(f.away, p.1 * 100, "primes_europe", &format!("{n} : victoire")),
            _ => {
                self.pay(f.home, p.2 * 100, "primes_europe", &format!("{n} : nul"));
                self.pay(f.away, p.2 * 100, "primes_europe", &format!("{n} : nul"));
            }
        }
    }
}
