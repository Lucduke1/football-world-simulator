//! Outils de la MFA : choix des mouvements, licences, reports, rachats, fusions,
//! créations de clubs, quotas européens, dossiers d'enquête. Tout est journalisé en actualités.
use crate::generate;
use crate::model::*;
use crate::params;
use crate::world::World;
use fws_rng::WorldSeed;
use fws_rules::season::{next_season, playoff_ties, Movement, Reason, SeasonInput};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Investigation {
    pub id: u32,
    pub club_uid: String,
    pub club: String,
    pub subject: String,
    pub opened: String,
    pub closed: Option<String>,
    pub outcome: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MoveView {
    pub club_uid: String,
    pub club: String,
    pub from: String,
    pub to: String,
    pub reason: &'static str,
    pub up: bool,
    pub licence: bool,
    /// Clubs du même groupe d'origine qui peuvent prendre cette place.
    pub alternatives: Vec<(String, String)>,
}

pub fn reason_fr(r: &Reason) -> &'static str {
    match r {
        Reason::Relegated => "Relégation",
        Reason::PromotedDirect => "Montée directe",
        Reason::PromotedBestAcrossGroups => "Meilleur classé entre groupes",
        Reason::PromotedPlayoff => "Vainqueur de barrage",
    }
}

fn level(w: &World, div: &str) -> u8 {
    w.pyramid.division(div).map(|d| d.level).unwrap_or(9)
}

/// Remplace des clubs dans les mouvements proposés (même groupe d'origine), puis contrôle les licences.
pub fn apply_swaps(w: &World, moves: &mut [Movement], swaps: &[(String, String)]) -> Result<(), String> {
    for (old, new) in swaps {
        if old == new {
            continue;
        }
        let i = moves.iter().position(|m| &m.club == old).ok_or_else(|| format!("{old} n'est pas dans les mouvements"))?;
        if moves.iter().any(|m| &m.club == new) {
            return Err("ce club est déjà concerné par un autre mouvement".into());
        }
        let n = w.clubs.iter().position(|c| &c.uid == new).ok_or("club inconnu")?;
        if (w.clubs[n].division.as_str(), w.clubs[n].group.as_str()) != (moves[i].from.0.as_str(), moves[i].from.1.as_str()) {
            return Err(format!("{} n'est pas dans le même groupe", w.clubs[n].name));
        }
        moves[i].club = new.clone();
    }
    let bad: Vec<String> = moves
        .iter()
        .filter(|m| level(w, &m.to.0) < level(w, &m.from.0))
        .map(|m| w.idx(&m.club))
        .filter(|&c| !w.clubs[c].licence)
        .map(|c| w.clubs[c].name.clone())
        .collect();
    if !bad.is_empty() {
        return Err(format!("sans licence, ne peut pas monter : {} (remplacez-le)", bad.join(", ")));
    }
    Ok(())
}

impl World {
    pub fn movement_views(&self) -> Vec<MoveView> {
        let Some(moves) = &self.proposed else { return vec![] };
        let mut moves: Vec<&Movement> = moves.iter().collect();
        moves.sort_by_key(|m| (level(self, &m.from.0), m.from.1.clone(), level(self, &m.to.0)));
        moves
            .iter()
            .map(|m| {
                let c = self.idx(&m.club);
                let alternatives = (0..self.clubs.len())
                    .filter(|&o| self.clubs[o].division == m.from.0 && self.clubs[o].group == m.from.1 && !self.proposed.as_ref().is_some_and(|all| all.iter().any(|x| x.club == self.clubs[o].uid)))
                    .map(|o| (self.clubs[o].uid.clone(), self.clubs[o].name.clone()))
                    .collect();
                MoveView {
                    club_uid: m.club.clone(),
                    club: self.clubs[c].name.clone(),
                    from: format!("{} {}", self.division_name(&m.from.0), m.from.1),
                    to: format!("{} {}", self.division_name(&m.to.0), m.to.1),
                    reason: reason_fr(&m.reason),
                    up: level(self, &m.to.0) < level(self, &m.from.0),
                    licence: self.clubs[c].licence,
                    alternatives,
                }
            })
            .collect()
    }

    /// Zones projetées : « up », « down » ou « barrage », d'après le classement actuel.
    pub fn projection(&self) -> Vec<(String, &'static str)> {
        let kind = |w: &World, m: &Movement| if level(w, &m.to.0) < level(w, &m.from.0) { "up" } else { "down" };
        if let Some(moves) = &self.proposed {
            return moves.iter().map(|m| (m.club.clone(), kind(self, m))).collect();
        }
        let (rankings, stats) = self.rankings();
        let input = SeasonInput { pyramid: &self.pyramid, rankings: &rankings, stats: &stats };
        let ties = playoff_ties(&input).unwrap_or_default();
        let winners: Vec<String> = ties.iter().map(|t| t.home_second_leg.clone()).collect();
        let mut draw = WorldSeed(self.seed).stream("projection");
        let mut out: Vec<(String, &'static str)> = match next_season(&input, &winners, &mut draw) {
            Ok((_, moves)) => moves.iter().map(|m| (m.club.clone(), kind(self, m))).collect(),
            Err(_) => vec![],
        };
        for t in &ties {
            for u in [&t.home_second_leg, &t.other] {
                out.retain(|(x, _)| x != u);
                out.push((u.clone(), "barrage"));
            }
        }
        out
    }

    pub fn next_match_day(&self, c: ClubIdx) -> Option<i64> {
        self.fixtures
            .iter()
            .filter(|f| f.result.is_none() && f.day > self.day && (f.home == c || f.away == c))
            .map(|f| f.day)
            .min()
    }

    pub fn set_licence(&mut self, c: ClubIdx, ok: bool, reason: &str) {
        self.clubs[c].licence = ok;
        let n = self.clubs[c].name.clone();
        if ok {
            self.news("Institutions", &format!("La MFA accorde sa licence à {n}"), reason);
        } else {
            self.news("Institutions", &format!("La MFA retire la licence de {n}"), &format!("{reason} — le club ne pourra pas monter."));
        }
    }

    pub fn postpone(&mut self, fixture_id: u32, new_day: i64) -> Result<String, String> {
        let i = self.fixtures.iter().position(|f| f.id == fixture_id).ok_or("match inconnu")?;
        let f = &self.fixtures[i];
        if f.result.is_some() {
            return Err("match déjà joué".into());
        }
        if new_day <= self.day {
            return Err("la nouvelle date doit être dans le futur".into());
        }
        if new_day > crate::schedule::season_dates(self.season).end {
            return Err("la nouvelle date dépasse la fin de saison".into());
        }
        let (h, a) = (f.home, f.away);
        if self.fixtures.iter().any(|x| x.id != fixture_id && x.day == new_day && [x.home, x.away].iter().any(|c| *c == h || *c == a)) {
            return Err("un des deux clubs joue déjà ce jour-là".into());
        }
        self.fixtures[i].day = new_day;
        let t = format!("{} – {}", self.clubs[h].name, self.clubs[a].name);
        let d = fws_core::WorldDay(new_day).to_civil().to_string();
        self.news("Institutions", &format!("Match reporté : {t}"), &format!("Nouvelle date : {d}."));
        Ok(format!("{t} reporté au {d}."))
    }

    /// Rachat : vous prenez (ou cédez) le contrôle d'un club.
    pub fn set_control(&mut self, c: ClubIdx, on: bool) {
        let uid = self.clubs[c].uid.clone();
        if on {
            let _ = self.add_mandate("president", &uid);
        } else {
            for id in self.mandates.iter().filter(|m| m.entity == uid).map(|m| m.id).collect::<Vec<_>>() {
                let _ = self.remove_mandate(id);
            }
        }
        let n = self.clubs[c].name.clone();
        if on {
            self.news("Clubs", &format!("Rachat : {n} change de propriétaire"), "Le groupe Genestet prend le contrôle du club.");
        } else {
            self.news("Clubs", &format!("{n} est cédé"), "Le groupe Genestet quitte le club.");
        }
    }

    /// Fusion : l'effectif et le solde de `b` rejoignent `a` ; la place de `b` est reprise par un club refondé (généré).
    pub fn merge(&mut self, a: ClubIdx, b: ClubIdx, new_name: &str) -> Result<String, String> {
        if a == b {
            return Err("choisissez deux clubs différents".into());
        }
        let (na, nb) = (self.clubs[a].name.clone(), self.clubs[b].name.clone());
        for p in self.players.iter_mut() {
            if p.club == Some(b) && !p.retired {
                p.club = Some(a);
            }
        }
        let bal = self.clubs[b].balance;
        self.pay(b, -bal, "fusion", &format!("Fusion avec {na}"));
        self.pay(a, bal, "fusion", &format!("Fusion avec {nb}"));
        if !new_name.trim().is_empty() {
            self.clubs[a].name = new_name.trim().into();
        }
        let mut s = WorldSeed(self.seed).stream(&format!("merge/{}/{}", self.day, self.clubs[b].uid));
        let city = self.clubs[b].city.clone();
        self.clubs[b].name = crate::names::club_name(&mut s, &city);
        self.clubs[b].colors = crate::names::colors(&mut s);
        self.clubs[b].provenance = Provenance::Generated;
        self.clubs[b].reputation = self.clubs[b].reputation.saturating_sub(20);
        let ub = self.clubs[b].uid.clone();
        self.mandates.retain(|m| m.entity != ub);
        self.clubs[b].controlled = false;
        let debts = std::mem::take(&mut self.clubs[b].debts);
        for mut d in debts {
            d.id = self.clubs[a].debts.iter().map(|x| x.id).max().unwrap_or(0) + 1;
            self.clubs[a].debts.push(d);
        }
        let lvl = self.level(b);
        for (k, pos) in generate::SQUAD_POS.iter().enumerate() {
            let mut p = generate::generated_player(&mut s, format!("M{}-{}-{k:02}", self.day, self.clubs[b].uid), *pos, params::generated_level_gen(lvl), self.season, Some(b), false);
            p.wage = generate::wage_for(p.gen(), lvl);
            self.players.push(p);
        }
        let (fa, fb) = (self.clubs[a].name.clone(), self.clubs[b].name.clone());
        self.news("Institutions", &format!("Fusion : {na} et {nb} deviennent {fa}"), &format!("La place de {nb} est reprise par un club refondé : {fb} (généré)."));
        Ok(format!("Fusion faite : {fa}. Nouveau club à la place : {fb}."))
    }

    /// Création : un club généré est remplacé, à sa place, par un club défini par la MFA.
    pub fn create_club(&mut self, c: ClubIdx, name: &str, city: &str, stadium: &str, colors: &str) -> Result<String, String> {
        if self.clubs[c].provenance != Provenance::Generated {
            return Err("seule la place d'un club généré peut accueillir un nouveau club".into());
        }
        if name.trim().is_empty() || city.trim().is_empty() {
            return Err("nom et ville obligatoires".into());
        }
        let old = self.clubs[c].name.clone();
        let cl = &mut self.clubs[c];
        cl.name = name.trim().into();
        cl.city = city.trim().into();
        if !stadium.trim().is_empty() {
            cl.stadium = stadium.trim().into();
        }
        if !colors.trim().is_empty() {
            cl.colors = colors.trim().into();
        }
        let n = cl.name.clone();
        self.news("Institutions", &format!("Création du club {n}"), &format!("Il prend la place de {old}."));
        Ok(format!("{n} créé à la place de {old}."))
    }

    pub fn set_euro_quota(&mut self, div: &str, n: u8) -> Result<(), String> {
        if self.pyramid.division(div).is_none() {
            return Err("division inconnue".into());
        }
        self.euro_quotas.retain(|(d, _)| d != div);
        self.euro_quotas.push((div.into(), n));
        Ok(())
    }

    pub fn open_investigation(&mut self, c: ClubIdx, subject: &str) -> Result<u32, String> {
        if subject.trim().is_empty() {
            return Err("objet obligatoire".into());
        }
        let id = self.investigations.iter().map(|i| i.id).max().unwrap_or(0) + 1;
        let club = self.clubs[c].name.clone();
        self.investigations.push(Investigation { id, club_uid: self.clubs[c].uid.clone(), club: club.clone(), subject: subject.trim().into(), opened: self.date(), closed: None, outcome: None });
        self.news("Institutions", &format!("La MFA ouvre une enquête sur {club}"), subject.trim());
        Ok(id)
    }

    pub fn close_investigation(&mut self, id: u32, outcome: &str, points: i32, fine: i64, ban_days: i64) -> Result<(), String> {
        let i = self.investigations.iter().position(|x| x.id == id && x.closed.is_none()).ok_or("dossier inconnu ou déjà clos")?;
        let uid = self.investigations[i].club_uid.clone();
        let c = self.idx(&uid);
        self.investigations[i].closed = Some(self.date());
        self.investigations[i].outcome = Some(outcome.trim().to_string());
        if points > 0 || fine > 0 || ban_days > 0 {
            self.sanction(c, points, fine, ban_days, &format!("Enquête n° {id} : {}", outcome.trim()));
        } else {
            let n = self.clubs[c].name.clone();
            self.news("Institutions", &format!("Enquête close sur {n}"), &format!("{} — sans sanction.", outcome.trim()));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicBool;

    fn world() -> World {
        World::new(2027, fws_rules::official_pyramid(), &[], &[])
    }

    #[test]
    fn generated_gen_follows_level_ranges() {
        let w = world();
        for lvl in 2..=9u8 {
            let lo = params::generated_level_gen(lvl);
            let g: Vec<i32> = w.players.iter().filter(|p| p.team == 0 && p.club.map(|c| w.level(c)) == Some(lvl) && p.club.map(|c| !w.is_foreign(c)).unwrap_or(false) && !p.uid.starts_with("CAREER")).map(|p| p.gen() as i32).collect();
            let mean = g.iter().sum::<i32>() / g.len() as i32; eprintln!("niv {lvl} moy {mean} min {} max {}", g.iter().min().unwrap(), g.iter().max().unwrap());
            let inside = g.iter().filter(|&&x| x >= lo - 3 && x <= lo + 15 + 3).count();
            assert!(inside * 100 / g.len() >= 90, "niveau {lvl} : {} % dans {}–{}", inside * 100 / g.len(), lo, lo + 15);
        }
    }

    #[test]
    fn mfa_tools_work() {
        let mut w = world();
        let stop = AtomicBool::new(false);
        assert!(!w.projection().is_empty());
        let c = 0;
        let d = w.next_match_day(c).unwrap();
        let f = w.fixtures.iter().find(|f| f.day == d && (f.home == c || f.away == c)).unwrap().id;
        assert!(w.postpone(f, w.day).is_err());
        w.postpone(f, d + 2).unwrap();
        w.set_control(5, true);
        assert!(w.clubs[5].controlled);
        let before = w.players.iter().filter(|p| p.club == Some(1)).count();
        w.merge(1, 2, "Fusionnés").unwrap();
        assert_eq!(w.clubs[1].name, "Fusionnés");
        assert!(w.players.iter().filter(|p| p.club == Some(1)).count() > before);
        assert_eq!(w.players.iter().filter(|p| p.club == Some(2)).count(), 25);
        let id = w.open_investigation(3, "Comptes").unwrap();
        w.close_investigation(id, "Irrégularités", 3, 0, 0).unwrap();
        assert_eq!(w.clubs[3].points_penalty, 3);
        // Fin de saison : échange et licence.
        w.advance_to(w.day + 4000, &stop);
        let views = w.movement_views();
        let up = views.iter().find(|v| v.up && !v.alternatives.is_empty()).unwrap().clone();
        let alt = up.alternatives[0].0.clone();
        let ai = w.idx(&alt);
        w.set_licence(ai, false, "dossier incomplet");
        assert!(w.validate_promotions(&[(up.club_uid.clone(), alt.clone())]).is_err(), "licence manquante");
        w.set_licence(ai, true, "régularisé");
        let from = (w.clubs[ai].division.clone(), ());
        w.validate_promotions(&[(up.club_uid.clone(), alt.clone())]).unwrap();
        assert_ne!(w.clubs[ai].division, from.0, "le remplaçant est monté");
    }
}
