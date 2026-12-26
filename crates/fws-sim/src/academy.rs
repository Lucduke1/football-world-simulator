//! Centres de formation (amendement du 2026-12-25, D-38 à D-42) : U19 et U17, 14 à 19 ans,
//! 10 joueurs par équipe à la création, 3 à 6 arrivées par saison, matchs « artificiels » (statistiques seulement).
use crate::generate;
use crate::model::*;
use crate::params;
use crate::world::World;
use fws_core::WorldDay;
use fws_rng::{Stream, WorldSeed};

impl World {
    /// GEN visé d'un jeune : niveau du club (division) et qualité du centre (D-38).
    fn youth_target(&self, c: ClubIdx, age: i32, rng: &mut Stream) -> (i32, u8) {
        let lo = params::generated_level_gen(self.level(c));
        let q = self.clubs[c].academy as i32;
        let gen = lo - 6 - generate::generated_malus(rng) + (q - 50) / 5 - (19 - age) * 3 + rng.below(9) as i32 - 4;
        let pot = (lo + 8 + (q - 50) / 3 + rng.below(13) as i32 - 2).max(gen + 3 + (19 - age) * 2);
        (gen.clamp(10, 90), pot.clamp(15, 99) as u8)
    }

    fn youth_player(&mut self, c: ClubIdx, age: i32, uid: String, rng: &mut Stream) -> Player {
        // Répartition réaliste : autant de milieux et d'ailiers que d'avants-centres est rare dans un vrai centre.
        let pos = crate::foreign::BALANCED[rng.below(25) as usize];
        let (target, pot) = self.youth_target(c, age, rng);
        let mut p = generate::generated_player(rng, uid, pos, 30, self.season, Some(c), false);
        p.birth = (self.season - age, 1 + rng.below(12) as u8, 1 + rng.below(28) as u8);
        p.attrs = generate::gen_attrs(rng, pos, target);
        p.potential = pot.max(p.gen());
        p.team = if age >= 17 { 19 } else { 17 };
        p.wage = 0;
        p.contract_end_year = self.season + (20 - age).max(1);
        self.with_profile(p)
    }

    /// Création des centres (10 U19 de 17 à 19 ans, 10 U17 de 14 à 16 ans) pour les clubs de Miréva.
    pub fn init_academies(&mut self) {
        let mut rng = WorldSeed(self.seed).stream("academies/init");
        for c in 0..self.clubs.len() {
            if self.is_foreign(c) {
                continue;
            }
            let lvl = self.level(c);
            self.clubs[c].academy = (params::academy_base(lvl) + rng.below(17) as i32 - 8).clamp(5, 99) as u8;
            for k in 0..20 {
                let age = if k < 10 { 17 + (k % 3) as i32 } else { 14 + (k % 3) as i32 };
                let p = self.youth_player(c, age, format!("ACA-{}-{k:02}", self.clubs[c].uid), &mut rng);
                self.players.push(p);
            }
        }
    }

    pub fn academy(&self, c: ClubIdx, team: u8) -> Vec<PlayerIdx> {
        (0..self.players.len()).filter(|&p| self.players[p].club == Some(c) && self.players[p].team == team && !self.players[p].retired).collect()
    }

    /// Matchs « artificiels » du samedi : rien n'est enregistré sauf les statistiques des joueurs (D-41).
    pub fn youth_matchday(&mut self) {
        let mut rng = WorldSeed(self.seed).stream(&format!("youth/{}", self.day));
        let mut by_club: std::collections::BTreeMap<(ClubIdx, u8), Vec<PlayerIdx>> = Default::default();
        for (i, p) in self.players.iter().enumerate() {
            if p.team != 0 && !p.retired {
                if let Some(c) = p.club {
                    by_club.entry((c, p.team)).or_default().push(i);
                }
            }
        }
        for (_, squad) in by_club {
            let avg = squad.iter().map(|&p| self.players[p].gen() as i32).sum::<i32>() / squad.len().max(1) as i32;
            let conceded = rng.below(4);
            for p in squad {
                if rng.below(100) >= 85 || self.players[p].injured_until > self.day {
                    continue;
                }
                let g = self.players[p].gen() as i32;
                let pos = self.players[p].pos;
                let (gp, ap) = match pos {
                    Pos::BU => (45, 15),
                    Pos::AG | Pos::AD => (28, 25),
                    Pos::MOC => (22, 28),
                    Pos::MC => (10, 18),
                    Pos::G => (0, 1),
                    _ => (5, 8),
                };
                let st = &mut self.players[p].stats;
                st.apps += 1;
                if rng.below(100) < gp + (g - avg).max(0) as u64 {
                    st.goals += 1;
                }
                if rng.below(100) < ap {
                    st.assists += 1;
                }
                if pos == Pos::G && conceded == 0 {
                    st.clean_sheets += 1;
                }
                let r = (60 + (g - avg) + rng.below(21) as i32 - 10).clamp(40, 95);
                st.rating_sum += r as u32;
            }
        }
    }

    /// Fin de saison : U17 → U19, sortie des U19 non retenus (agents libres), 3 à 6 arrivées par centre.
    pub fn academy_new_season(&mut self) -> (usize, usize, usize) {
        let mut rng = WorldSeed(self.seed).stream(&format!("academies/{}", self.season));
        let day = self.day;
        let (mut promoted, mut released, mut arrived) = (0, 0, 0);
        for p in 0..self.players.len() {
            if self.players[p].team == 0 || self.players[p].retired {
                continue;
            }
            let age = self.players[p].age(WorldDay(day));
            let Some(c) = self.players[p].club else { continue };
            if self.players[p].team == 17 && age >= 17 {
                self.players[p].team = 19;
            }
            if self.players[p].team == 19 && age >= 20 {
                // Le club choisit (D-40). Clubs gérés par l'IA : promotion si le joueur tient sa place, sinon il part.
                let squad = self.squad(c);
                let mut g: Vec<u8> = squad.iter().map(|&q| self.players[q].gen()).collect();
                g.sort_unstable();
                let median = g.get(g.len() / 2).copied().unwrap_or(0);
                if !self.clubs[c].controlled && (self.players[p].gen() + 4 >= median || squad.len() < 22) {
                    self.promote_player(p);
                    promoted += 1;
                } else {
                    self.players[p].team = 0;
                    self.players[p].club = None;
                    released += 1;
                }
            }
        }
        for c in 0..self.clubs.len() {
            if self.is_foreign(c) {
                continue;
            }
            let n = 3 + rng.below(4) as usize;
            for k in 0..n {
                let age = [14, 14, 14, 15, 15, 16][rng.below(6) as usize];
                let p = self.youth_player(c, age, format!("ACA{}-{}-{k}", self.season, self.clubs[c].uid), &mut rng);
                self.players.push(p);
                arrived += 1;
            }
        }
        (promoted, released, arrived)
    }

    fn promote_player(&mut self, p: PlayerIdx) {
        let c = self.players[p].club.unwrap();
        self.players[p].team = 0;
        self.players[p].contract_end_year = self.season + 3;
        self.players[p].wage = generate::wage_for(self.players[p].gen(), self.level(c));
    }

    /// Promotion décidée par le président (club contrôlé).
    pub fn promote(&mut self, p: PlayerIdx) -> Result<String, String> {
        let c = self.players[p].club.ok_or("joueur sans club")?;
        if !self.clubs[c].controlled {
            return Err("promotion réservée à vos clubs".into());
        }
        if self.players[p].team == 0 {
            return Err("déjà en équipe première".into());
        }
        self.promote_player(p);
        let (n, cn) = (self.players[p].name.clone(), self.clubs[c].name.clone());
        self.news("Joueurs", &format!("{n} intègre l'équipe première de {cn}"), "Premier contrat professionnel (3 ans).");
        Ok(format!("{n} rejoint l'équipe première."))
    }

    /// Investissement dans le centre (D-42) : un point de qualité par tranche, coût selon la division (provisoire).
    pub fn invest_academy(&mut self, c: ClubIdx, euros: i64) -> Result<String, String> {
        if !self.clubs[c].controlled {
            return Err("investissement réservé à vos clubs".into());
        }
        let cost = params::academy_point_cost(self.level(c));
        let room = 99 - self.clubs[c].academy as i64;
        let pts = (euros / cost).min(room);
        if pts <= 0 {
            return Err(format!("un point coûte {} € (qualité maximale 99)", cost));
        }
        self.pay(c, -pts * cost * 100, "formation", &format!("Investissement centre de formation (+{pts})"));
        self.clubs[c].academy += pts as u8;
        Ok(format!("Qualité du centre : {} (+{pts}) pour {} €.", self.clubs[c].academy, pts * cost))
    }
}
