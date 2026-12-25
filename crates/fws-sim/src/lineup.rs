//! Compositions tactiques (V0.9) : onze placé poste par poste, remplaçants, capitaine, tireurs.
//! Les compositions d'un club contrôlé sont enregistrées dans la sauvegarde ; l'IA garde le choix automatique.

use crate::engine;
use crate::model::*;
use crate::world::World;
use fws_core::WorldDay;

/// Postes des onze (gardien en premier) pour un dispositif.
pub fn formation_slots(f: &str) -> Vec<Pos> {
    use Pos::*;
    match f {
        "4-3-3" => vec![G, DG, DC, DC, DD, MC, MDC, MC, AG, BU, AD],
        "4-2-3-1" => vec![G, DG, DC, DC, DD, MDC, MDC, AG, MOC, AD, BU],
        "3-5-2" => vec![G, DC, DC, DC, AG, MC, MDC, MC, AD, BU, BU],
        "5-3-2" => vec![G, DG, DC, DC, DC, DD, MC, MDC, MC, BU, BU],
        "4-5-1" => vec![G, DG, DC, DC, DD, AG, MC, MDC, MC, AD, BU],
        _ => vec![G, DG, DC, DC, DD, AG, MC, MC, AD, BU, BU],
    }
}

pub struct Resolved {
    pub xi: Vec<PlayerIdx>,
    pub slots: Vec<Pos>,
    pub bench: Vec<PlayerIdx>,
    pub captain: Option<PlayerIdx>,
    pub penalty: Option<PlayerIdx>,
    pub free_kick: Option<PlayerIdx>,
    pub corner: Option<PlayerIdx>,
}

impl World {
    fn available(&self, p: PlayerIdx, day: i64) -> bool {
        let pl = &self.players[p];
        pl.injured_until <= day && pl.suspended == 0 && !pl.retired
    }

    fn idx_of(&self, uid: &Option<String>) -> Option<PlayerIdx> {
        let u = uid.as_ref()?;
        self.players.iter().position(|p| &p.uid == u)
    }

    /// Composition utilisée pour un match : celle du club s'il est contrôlé et en a une, sinon le choix automatique.
    pub fn resolved_lineup(&self, c: ClubIdx, day: i64) -> Resolved {
        let club = &self.clubs[c];
        let squad = self.squad(c);
        if club.controlled {
            if let Some(l) = club.lineups.get(club.active_lineup) {
                let mut xi: Vec<PlayerIdx> = vec![];
                let mut slots: Vec<Pos> = vec![];
                for (uid, slot) in &l.xi {
                    let p = self.idx_of(&Some(uid.clone())).filter(|p| squad.contains(p) && self.available(*p, day) && !xi.contains(p));
                    let p = p.or_else(|| {
                        // Titulaire indisponible : le meilleur remplaçant disponible pour ce poste.
                        squad
                            .iter()
                            .copied()
                            .filter(|q| self.available(*q, day) && !xi.contains(q) && (*slot == Pos::G) == (self.players[*q].pos == Pos::G))
                            .max_by(|a, b| {
                                let ka = self.players[*a].pos.fit(*slot) * self.players[*a].gen() as f64;
                                let kb = self.players[*b].pos.fit(*slot) * self.players[*b].gen() as f64;
                                ka.partial_cmp(&kb).unwrap().then(self.players[*b].uid.cmp(&self.players[*a].uid))
                            })
                    });
                    if let Some(p) = p {
                        xi.push(p);
                        slots.push(*slot);
                    }
                }
                if xi.len() == 11 {
                    let mut bench: Vec<PlayerIdx> = l
                        .bench
                        .iter()
                        .filter_map(|u| self.idx_of(&Some(u.clone())))
                        .filter(|p| squad.contains(p) && self.available(*p, day) && !xi.contains(p))
                        .collect();
                    for &p in &squad {
                        if bench.len() >= 9 {
                            break;
                        }
                        if self.available(p, day) && !xi.contains(&p) && !bench.contains(&p) {
                            bench.push(p);
                        }
                    }
                    let keep = |o: &Option<String>| self.idx_of(o).filter(|p| xi.contains(p));
                    return Resolved {
                        captain: keep(&l.captain),
                        penalty: keep(&l.penalties),
                        free_kick: keep(&l.free_kicks),
                        corner: keep(&l.corners),
                        xi,
                        slots,
                        bench,
                    };
                }
            }
        }
        let (xi, bench) = engine::pick_lineup(&squad, &self.players, day, &club.formation);
        Resolved { xi, slots: vec![], bench, captain: None, penalty: None, free_kick: None, corner: None }
    }

    /// Proposition automatique : le meilleur onze placé poste par poste.
    pub fn auto_lineup(&self, c: ClubIdx, formation: &str) -> Lineup {
        let squad = self.squad(c);
        let day = self.day;
        let slots = formation_slots(formation);
        let mut used: Vec<PlayerIdx> = vec![];
        let mut xi: Vec<(String, Pos)> = vec![];
        for slot in &slots {
            let best = squad
                .iter()
                .copied()
                .filter(|p| self.available(*p, day) && !used.contains(p) && (*slot == Pos::G) == (self.players[*p].pos == Pos::G))
                .max_by(|a, b| {
                    let ka = self.players[*a].pos.fit(*slot) * self.players[*a].gen() as f64;
                    let kb = self.players[*b].pos.fit(*slot) * self.players[*b].gen() as f64;
                    ka.partial_cmp(&kb).unwrap().then(self.players[*b].uid.cmp(&self.players[*a].uid))
                });
            if let Some(p) = best {
                used.push(p);
                xi.push((self.players[p].uid.clone(), *slot));
            }
        }
        let mut rest: Vec<PlayerIdx> = squad.iter().copied().filter(|p| self.available(*p, day) && !used.contains(p)).collect();
        rest.sort_by_key(|&p| (std::cmp::Reverse(self.players[p].gen()), self.players[p].uid.clone()));
        let bench = rest.iter().take(9).map(|&p| self.players[p].uid.clone()).collect();
        let taker = |f: &dyn Fn(&Player) -> i32| xi.iter().filter_map(|(u, _)| self.players.iter().find(|p| &p.uid == u)).max_by_key(|p| (f(p), std::cmp::Reverse(p.uid.clone()))).map(|p| p.uid.clone());
        Lineup {
            name: "Composition auto".into(),
            formation: formation.into(),
            captain: taker(&|p| p.gen() as i32 + p.age(WorldDay(day)) / 2),
            penalties: taker(&|p| p.attrs[1] as i32),
            free_kicks: taker(&|p| p.attrs[1] as i32 + p.attrs[2] as i32),
            corners: taker(&|p| p.attrs[2] as i32),
            xi,
            bench,
        }
    }

    /// Enregistre (ou remplace, à nom égal) une composition ; elle devient la composition active.
    pub fn save_lineup(&mut self, c: ClubIdx, l: Lineup) -> Result<String, String> {
        if !self.clubs[c].controlled {
            return Err("composition réservée à vos clubs".into());
        }
        if !FORMATIONS.contains(&l.formation.as_str()) {
            return Err("dispositif inconnu".into());
        }
        if l.xi.len() != 11 {
            return Err("il faut exactement onze titulaires".into());
        }
        let squad = self.squad(c);
        let mut seen = vec![];
        for (u, _) in &l.xi {
            let p = self.players.iter().position(|p| &p.uid == u).ok_or("joueur inconnu")?;
            if !squad.contains(&p) {
                return Err(format!("{} n'est pas dans votre effectif", self.players[p].name));
            }
            if seen.contains(&p) {
                return Err("un joueur ne peut occuper qu'un poste".into());
            }
            seen.push(p);
        }
        if l.xi.iter().filter(|(_, s)| *s == Pos::G).count() != 1 {
            return Err("un seul gardien est requis".into());
        }
        if l.bench.iter().any(|u| l.xi.iter().any(|(x, _)| x == u)) || l.bench.len() > 9 {
            return Err("remplaçants invalides (9 au plus, différents des titulaires)".into());
        }
        let name = if l.name.trim().is_empty() { "Composition".to_string() } else { l.name.trim().to_string() };
        let mut l = l;
        l.name = name.clone();
        self.clubs[c].formation = l.formation.clone();
        match self.clubs[c].lineups.iter().position(|x| x.name == name) {
            Some(i) => {
                self.clubs[c].lineups[i] = l;
                self.clubs[c].active_lineup = i;
            }
            None => {
                if self.clubs[c].lineups.len() >= 12 {
                    return Err("12 compositions au plus".into());
                }
                self.clubs[c].lineups.push(l);
                self.clubs[c].active_lineup = self.clubs[c].lineups.len() - 1;
            }
        }
        Ok(format!("Composition « {name} » enregistrée et active."))
    }

    pub fn activate_lineup(&mut self, c: ClubIdx, name: &str) -> Result<(), String> {
        let i = self.clubs[c].lineups.iter().position(|l| l.name == name).ok_or("composition inconnue")?;
        self.clubs[c].formation = self.clubs[c].lineups[i].formation.clone();
        self.clubs[c].active_lineup = i;
        Ok(())
    }

    pub fn delete_lineup(&mut self, c: ClubIdx, name: &str) -> Result<(), String> {
        let i = self.clubs[c].lineups.iter().position(|l| l.name == name).ok_or("composition inconnue")?;
        self.clubs[c].lineups.remove(i);
        self.clubs[c].active_lineup = 0;
        Ok(())
    }
}
