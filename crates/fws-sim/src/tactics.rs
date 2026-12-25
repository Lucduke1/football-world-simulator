//! Dispositifs tactiques (V0.10) : placement (x : gauche → droite, y : but → attaque, 0–100), poste et rôle de chaque titulaire,
//! influence sur l'équipe (attaque, milieu, défense) et choix par les entraîneurs de l'IA.

use crate::model::*;
use crate::world::World;
use fws_core::WorldDay;
use fws_rng::WorldSeed;

#[derive(Debug, Clone, Copy, serde::Serialize)]
pub struct Slot {
    pub pos: Pos,
    pub x: u8,
    pub y: u8,
    pub role: &'static str,
}

pub struct Formation {
    pub slots: Vec<Slot>,
    /// Multiplicateurs attaque, milieu, défense (provisoires).
    pub mods: (f64, f64, f64),
    pub style: &'static str,
}

/// Dispositifs proposés dans le jeu.
pub const ALL: [&str; 20] = [
    "3-4-3", "3-2-4-1", "3-3-4", "3-5-2", "3-4-1-2", "3-4-2-1",
    "4-3-3 offensif", "4-3-3 défensif", "4-3-3 pointe basse", "4-3-3 à plat",
    "4-4-2", "4-4-2 losange", "4-2-3-1", "4-1-4-1", "4-4-1-1", "4-5-1", "4-3-1-2", "4-2-4",
    "5-3-2", "5-4-1",
];

/// Nom canonique : anciens noms, variantes du fichier Osiris (« 3-4-3 direct », « 4-3-3 (8-6-8) »).
pub fn canonical(name: &str) -> Option<&'static str> {
    let n = name.trim();
    if let Some(f) = ALL.iter().find(|f| **f == n) {
        return Some(f);
    }
    match n {
        "4-3-3" | "4-3-3 (8-6-8)" => return Some("4-3-3 pointe basse"),
        "4-3-3 (8-10-8)" => return Some("4-3-3 offensif"),
        _ => {}
    }
    let head = n.split([' ', '(']).next().unwrap_or("");
    ALL.iter().find(|f| **f == head).copied()
}

fn s(pos: Pos, x: u8, y: u8, role: &'static str) -> Slot {
    Slot { pos, x, y, role }
}

pub fn get(name: &str) -> Formation {
    use Pos::*;
    let gk = |r| s(G, 50, 5, r);
    let back4 = |lat: &'static str, y: u8| vec![s(DG, 12, y, lat), s(DC, 37, 20, "Défenseur relanceur"), s(DC, 63, 20, "Défenseur physique"), s(DD, 88, y, lat)];
    let back3 = || vec![s(DC, 24, 22, "Défenseur relanceur"), s(DC, 50, 18, "Libéro"), s(DC, 76, 22, "Défenseur physique")];
    let front3 = |w: &'static str| vec![s(AG, 16, 78, w), s(BU, 50, 88, "Avant-centre"), s(AD, 84, 78, w)];
    let two = |a: &'static str, b: &'static str| vec![s(BU, 38, 86, a), s(BU, 62, 86, b)];
    let f = canonical(name).unwrap_or("4-4-2");
    let (keeper, rows, mods, style): (&'static str, Vec<Vec<Slot>>, (f64, f64, f64), &'static str) = match f {
        "3-4-3" => ("Gardien-libéro", vec![back3(), vec![s(DG, 9, 48, "Piston"), s(MC, 38, 46, "Récupérateur"), s(MC, 62, 46, "Relayeur"), s(DD, 91, 48, "Piston")], front3("Ailier")], (1.06, 1.0, 0.95), "Offensif, largeur et pressing"),
        "3-2-4-1" => ("Gardien-libéro", vec![back3(), vec![s(MDC, 38, 38, "Sentinelle"), s(MDC, 62, 38, "Relayeur")], vec![s(AG, 10, 66, "Ailier fixateur"), s(MOC, 37, 66, "Meneur de jeu"), s(MOC, 63, 66, "Meneur de jeu"), s(AD, 90, 66, "Ailier fixateur")], vec![s(BU, 50, 88, "Avant-centre")]], (1.03, 1.06, 0.95), "Possession et occupation des intervalles"),
        "3-3-4" => ("Gardien-libéro", vec![back3(), vec![s(MC, 26, 46, "Relayeur"), s(MDC, 50, 40, "Récupérateur"), s(MC, 74, 46, "Relayeur")], vec![s(AG, 11, 78, "Ailier"), s(BU, 38, 87, "Buteur de profondeur"), s(BU, 62, 87, "Pivot"), s(AD, 89, 78, "Ailier")]], (1.11, 0.96, 0.90), "Très offensif, risqué"),
        "3-5-2" => ("Gardien traditionnel", vec![back3(), vec![s(AG, 8, 50, "Piston"), s(MC, 32, 50, "Relayeur"), s(MDC, 50, 40, "Récupérateur"), s(MC, 68, 50, "Relayeur"), s(AD, 92, 50, "Piston")], two("Pivot", "Buteur de profondeur")], (1.01, 1.04, 0.97), "Domination du milieu"),
        "3-4-1-2" => ("Gardien traditionnel", vec![back3(), vec![s(DG, 9, 46, "Piston"), s(MC, 38, 43, "Récupérateur"), s(MC, 62, 43, "Relayeur"), s(DD, 91, 46, "Piston")], vec![s(MOC, 50, 66, "Meneur de jeu")], two("Pivot", "Buteur de profondeur")], (1.04, 1.01, 0.96), "Jeu axial autour du meneur"),
        "3-4-2-1" => ("Gardien-libéro", vec![back3(), vec![s(DG, 9, 46, "Piston"), s(MDC, 38, 42, "Récupérateur"), s(MC, 62, 44, "Relayeur"), s(DD, 91, 46, "Piston")], vec![s(MOC, 34, 70, "Meneur de jeu"), s(MOC, 66, 70, "Attaquant de soutien")], vec![s(BU, 50, 88, "Avant-centre")]], (1.02, 1.02, 0.98), "Équilibre et transitions"),
        "4-3-3 offensif" => ("Gardien-libéro", vec![back4("Latéral offensif", 30), vec![s(MC, 32, 47, "Relayeur"), s(MOC, 50, 62, "Meneur de jeu"), s(MC, 68, 47, "Relayeur")], front3("Ailier")], (1.07, 1.0, 0.94), "Offensif, meneur avancé"),
        "4-3-3 défensif" => ("Gardien traditionnel", vec![back4("Latéral défensif", 25), vec![s(MDC, 34, 38, "Récupérateur"), s(MC, 50, 50, "Relayeur"), s(MDC, 66, 38, "Récupérateur")], front3("Ailier de contre")], (0.96, 1.0, 1.06), "Bloc bas et contre-attaque"),
        "4-3-3 à plat" => ("Gardien traditionnel", vec![back4("Latéral", 28), vec![s(MC, 27, 49, "Relayeur"), s(MC, 50, 49, "Récupérateur"), s(MC, 73, 49, "Relayeur")], front3("Ailier")], (1.01, 1.03, 0.99), "Équilibré, milieu à trois en ligne"),
        "4-3-3 pointe basse" => ("Gardien-libéro", vec![back4("Latéral offensif", 28), vec![s(MC, 32, 53, "Relayeur"), s(MDC, 50, 38, "Sentinelle"), s(MC, 68, 53, "Relayeur")], front3("Ailier")], (1.02, 1.02, 1.0), "Possession avec sentinelle"),
        "4-4-2 losange" => ("Gardien traditionnel", vec![back4("Latéral offensif", 29), vec![s(MDC, 50, 36, "Sentinelle"), s(MC, 26, 49, "Relayeur"), s(MC, 74, 49, "Relayeur"), s(MOC, 50, 64, "Meneur de jeu")], two("Pivot", "Buteur de profondeur")], (1.03, 1.03, 0.97), "Jeu axial"),
        "4-2-3-1" => ("Gardien traditionnel", vec![back4("Latéral", 28), vec![s(MDC, 37, 40, "Récupérateur"), s(MDC, 63, 40, "Relayeur")], vec![s(AG, 14, 66, "Ailier"), s(MOC, 50, 67, "Meneur de jeu"), s(AD, 86, 66, "Ailier")], vec![s(BU, 50, 88, "Avant-centre")]], (1.02, 1.01, 1.01), "Équilibré, pressing"),
        "4-1-4-1" => ("Gardien traditionnel", vec![back4("Latéral", 26), vec![s(MDC, 50, 37, "Sentinelle")], vec![s(AG, 12, 60, "Ailier travailleur"), s(MC, 37, 55, "Relayeur"), s(MC, 63, 55, "Relayeur"), s(AD, 88, 60, "Ailier travailleur")], vec![s(BU, 50, 87, "Pivot")]], (0.97, 1.05, 1.03), "Contrôle du milieu"),
        "4-4-1-1" => ("Gardien traditionnel", vec![back4("Latéral défensif", 25), vec![s(AG, 12, 49, "Ailier travailleur"), s(MC, 37, 44, "Récupérateur"), s(MC, 63, 44, "Relayeur"), s(AD, 88, 49, "Ailier travailleur")], vec![s(MOC, 50, 70, "Attaquant de soutien")], vec![s(BU, 50, 88, "Buteur de profondeur")]], (0.98, 1.0, 1.04), "Bloc compact et contres"),
        "4-5-1" => ("Gardien traditionnel", vec![back4("Latéral défensif", 25), vec![s(AG, 10, 55, "Ailier travailleur"), s(MC, 31, 49, "Relayeur"), s(MDC, 50, 39, "Sentinelle"), s(MC, 69, 49, "Récupérateur"), s(AD, 90, 55, "Ailier travailleur")], vec![s(BU, 50, 87, "Pivot")]], (0.94, 1.05, 1.05), "Prudent, densité au milieu"),
        "4-3-1-2" => ("Gardien traditionnel", vec![back4("Latéral offensif", 29), vec![s(MC, 26, 45, "Relayeur"), s(MDC, 50, 38, "Récupérateur"), s(MC, 74, 45, "Relayeur")], vec![s(MOC, 50, 65, "Meneur de jeu")], two("Pivot", "Buteur de profondeur")], (1.03, 1.03, 0.97), "Jeu axial et combinaisons"),
        "4-2-4" => ("Gardien-libéro", vec![back4("Latéral", 28), vec![s(MC, 37, 46, "Récupérateur"), s(MC, 63, 46, "Relayeur")], vec![s(AG, 12, 78, "Ailier"), s(BU, 38, 87, "Pivot"), s(BU, 62, 87, "Buteur de profondeur"), s(AD, 88, 78, "Ailier")]], (1.09, 0.93, 0.95), "Jeu direct"),
        "5-3-2" => ("Gardien traditionnel", vec![vec![s(DG, 8, 32, "Piston"), s(DC, 28, 21, "Défenseur relanceur"), s(DC, 50, 17, "Libéro"), s(DC, 72, 21, "Défenseur physique"), s(DD, 92, 32, "Piston")], vec![s(MC, 28, 50, "Relayeur"), s(MDC, 50, 41, "Récupérateur"), s(MC, 72, 50, "Relayeur")], two("Pivot", "Buteur de profondeur")], (0.95, 0.99, 1.08), "Défensif et contres"),
        "5-4-1" => ("Gardien traditionnel", vec![vec![s(DG, 8, 28, "Latéral défensif"), s(DC, 28, 20, "Défenseur physique"), s(DC, 50, 17, "Libéro"), s(DC, 72, 20, "Défenseur physique"), s(DD, 92, 28, "Latéral défensif")], vec![s(AG, 14, 52, "Ailier de contre"), s(MC, 38, 46, "Récupérateur"), s(MC, 62, 46, "Relayeur"), s(AD, 86, 52, "Ailier de contre")], vec![s(BU, 50, 86, "Pivot")]], (0.90, 0.99, 1.12), "Très défensif"),
        _ => ("Gardien traditionnel", vec![back4("Latéral", 27), vec![s(AG, 12, 53, "Ailier"), s(MC, 37, 47, "Récupérateur"), s(MC, 63, 47, "Relayeur"), s(AD, 88, 53, "Ailier")], two("Pivot", "Buteur de profondeur")], (1.02, 0.98, 1.0), "Classique, deux attaquants"),
    };
    let mut slots = vec![gk(keeper)];
    slots.extend(rows.into_iter().flatten());
    Formation { slots, mods, style }
}

/// Dispositifs naturels d'une philosophie (feuille « Entraîneurs » du fichier Osiris).
fn by_philosophy(p: &str) -> &'static [&'static str] {
    match p {
        "Jeu sur les ailes" => &["4-3-3 à plat", "3-4-3", "4-4-2", "4-2-4", "4-2-3-1"],
        "Pressing haut" => &["4-3-3 offensif", "3-4-3", "4-2-3-1", "3-4-2-1", "4-3-1-2"],
        "Bloc bas et contre-attaque" => &["4-3-3 défensif", "5-4-1", "4-4-1-1", "5-3-2", "4-5-1"],
        "Jeu direct" => &["4-4-2", "4-2-4", "3-4-1-2", "3-5-2", "4-4-1-1"],
        "Jeu de possession" => &["3-2-4-1", "4-3-3 pointe basse", "4-1-4-1", "4-3-3 offensif", "4-4-2 losange"],
        "Football vertical" => &["3-4-3", "3-3-4", "4-2-3-1", "3-4-1-2", "4-3-3 offensif"],
        "Rigueur défensive" => &["5-3-2", "4-1-4-1", "4-3-3 défensif", "5-4-1", "4-5-1"],
        "Formation des jeunes" => &["4-3-3 à plat", "3-4-2-1", "4-3-3 pointe basse", "4-4-2 losange"],
        _ => &["4-2-3-1", "4-4-2", "4-3-3 à plat", "3-5-2", "4-1-4-1", "4-4-1-1", "4-3-1-2"],
    }
}
pub const PHILOSOPHIES: [&str; 10] = ["Jeu sur les ailes", "Pressing haut", "Bloc bas et contre-attaque", "Jeu direct", "Pragmatisme", "Gestion humaine", "Formation des jeunes", "Jeu de possession", "Football vertical", "Rigueur défensive"];

/// Meilleur onze poste par poste : les postes les plus spécialisés sont servis d'abord. Renvoie les titulaires dans l'ordre des postes.
pub fn best_xi(squad: &[PlayerIdx], players: &[Player], day: i64, formation: &str) -> (Vec<PlayerIdx>, Vec<Pos>, Vec<PlayerIdx>) {
    let slots: Vec<Pos> = get(formation).slots.iter().map(|s| s.pos).collect();
    let avail: Vec<PlayerIdx> = squad.iter().copied().filter(|&p| players[p].injured_until <= day && players[p].suspended == 0 && !players[p].retired).collect();
    let order = [Pos::G, Pos::DG, Pos::DD, Pos::AG, Pos::AD, Pos::MOC, Pos::MDC, Pos::BU, Pos::DC, Pos::MC];
    let mut chosen: Vec<Option<PlayerIdx>> = vec![None; slots.len()];
    let mut used: Vec<PlayerIdx> = vec![];
    let key = |p: PlayerIdx, sl: Pos| players[p].fit(sl) * (players[p].gen() as f64 - players[p].fatigue as f64 / 10.0);
    for o in order {
        for (i, sl) in slots.iter().enumerate().filter(|(_, s)| **s == o) {
            let best = avail.iter().copied().filter(|p| !used.contains(p) && (*sl == Pos::G || players[*p].pos != Pos::G)).max_by(|a, b| key(*a, *sl).partial_cmp(&key(*b, *sl)).unwrap().then_with(|| players[*b].uid.cmp(&players[*a].uid)));
            if let Some(b) = best {
                used.push(b);
                chosen[i] = Some(b);
            }
        }
    }
    let mut xi = vec![];
    let mut sl = vec![];
    for (i, c) in chosen.iter().enumerate() {
        if let Some(p) = c {
            xi.push(*p);
            sl.push(slots[i]);
        }
    }
    let mut rest: Vec<PlayerIdx> = avail.into_iter().filter(|p| !used.contains(p)).collect();
    rest.sort_by_key(|&p| (std::cmp::Reverse(players[p].gen()), players[p].uid.clone()));
    // Un gardien remplaçant d'abord, puis les meilleurs joueurs de champ.
    let mut bench: Vec<PlayerIdx> = rest.iter().copied().filter(|&p| players[p].pos == Pos::G).take(1).collect();
    bench.extend(rest.iter().copied().filter(|&p| players[p].pos != Pos::G).take(8));
    (xi, sl, bench)
}

impl World {
    /// Force d'un effectif dans un dispositif (niveau × adaptation au poste).
    fn formation_score(&self, squad: &[PlayerIdx], f: &str) -> f64 {
        let (xi, slots, _) = best_xi(squad, &self.players, self.day, f);
        xi.iter().zip(&slots).map(|(&p, &s)| self.players[p].fit(s) * self.players[p].gen() as f64).sum()
    }

    /// Chaque entraîneur de l'IA choisit son dispositif : ses tactiques (fichier Osiris) et sa philosophie, départagées par l'effectif.
    pub fn choose_formations(&mut self) {
        let mut by_club: std::collections::BTreeMap<ClubIdx, Vec<PlayerIdx>> = Default::default();
        for (i, p) in self.players.iter().enumerate() {
            if let (Some(c), 0, false) = (p.club, p.team, p.retired) {
                by_club.entry(c).or_default().push(i);
            }
        }
        for c in 0..self.clubs.len() {
            if self.clubs[c].kind == KIND_POOL || self.clubs[c].controlled {
                continue;
            }
            let mut rng = WorldSeed(self.seed).stream(&format!("tactics/{}/{}", self.season, self.clubs[c].uid));
            if self.clubs[c].philosophy.is_empty() {
                self.clubs[c].philosophy = PHILOSOPHIES[rng.below(10) as usize].into();
            }
            let squad = if self.clubs[c].kind == KIND_NATION { self.squad(c) } else { by_club.get(&c).cloned().unwrap_or_default() };
            let nat = by_philosophy(&self.clubs[c].philosophy);
            let mut cand: Vec<(&'static str, f64)> = self.clubs[c].tactics.iter().filter_map(|t| canonical(t)).enumerate().map(|(i, f)| (f, if i == 0 { 1.015 } else { 1.0 })).collect();
            for _ in 0..2 {
                cand.push((nat[rng.below(nat.len() as u64) as usize], 1.01));
            }
            let best = cand.into_iter().map(|(f, k)| (f, k * self.formation_score(&squad, f))).fold(("4-4-2", 0.0), |a, b| if b.1 > a.1 { b } else { a });
            self.clubs[c].formation = best.0.into();
        }
    }
}

/// Joueur : adaptation au poste en tenant compte de ses postes secondaires.
impl Player {
    pub fn fit(&self, slot: Pos) -> f64 {
        let b = self.pos.fit(slot);
        if self.alt.contains(&slot) { b.max(0.97) } else { b }
    }
    pub fn is_young(&self, day: WorldDay) -> bool {
        self.age(day) < 21
    }
}

// ---------- Profils de joueurs ----------

pub struct Profile {
    pub name: &'static str,
    pub pos: &'static [Pos],
    /// Écart sur vitesse, tir, passes, dribbles, défense, physique (gardien : plongeon, main, pied, réflexes, placement).
    pub bias: [i32; 6],
    /// Poids au tir, à la passe décisive, à la faute.
    pub play: (f64, f64, f64),
}

pub const PROFILES: [Profile; 17] = [
    Profile { name: "Gardien-libéro", pos: &[Pos::G], bias: [6, 0, 9, 7, -3, -3], play: (0.0, 1.4, 1.0) },
    Profile { name: "Gardien traditionnel", pos: &[Pos::G], bias: [-4, 3, -7, -6, 5, 4], play: (0.0, 0.8, 1.0) },
    Profile { name: "Défenseur relanceur", pos: &[Pos::DC], bias: [2, 0, 11, 6, -2, -5], play: (0.8, 1.5, 0.8) },
    Profile { name: "Défenseur physique", pos: &[Pos::DC], bias: [-4, 0, -7, -6, 3, 9], play: (1.3, 0.6, 1.3) },
    Profile { name: "Latéral offensif", pos: &[Pos::DD, Pos::DG], bias: [7, 4, 6, 7, -8, -3], play: (1.5, 1.8, 0.9) },
    Profile { name: "Latéral défensif", pos: &[Pos::DD, Pos::DG], bias: [-4, -4, -5, -5, 8, 5], play: (0.6, 0.7, 1.1) },
    Profile { name: "Milieu récupérateur", pos: &[Pos::MDC, Pos::MC], bias: [0, -5, -5, -4, 9, 8], play: (0.6, 0.7, 1.4) },
    Profile { name: "Milieu relayeur", pos: &[Pos::MDC, Pos::MC], bias: [4, 2, 2, 0, 2, 4], play: (1.1, 1.1, 1.0) },
    Profile { name: "Meneur de jeu", pos: &[Pos::MC, Pos::MOC, Pos::MDC], bias: [-4, 0, 10, 6, -6, -6], play: (0.9, 1.7, 0.7) },
    Profile { name: "Milieu offensif de percussion", pos: &[Pos::MOC], bias: [7, 8, -5, 4, 0, 2], play: (1.5, 0.9, 0.9) },
    Profile { name: "Ailier rapide et dribbleur", pos: &[Pos::AD, Pos::AG], bias: [9, 0, -7, 7, -4, -3], play: (1.1, 1.0, 0.8) },
    Profile { name: "Ailier créatif", pos: &[Pos::AD, Pos::AG], bias: [-5, -1, 11, 4, -2, -3], play: (0.8, 1.7, 0.7) },
    Profile { name: "Ailier buteur", pos: &[Pos::AD, Pos::AG], bias: [2, 9, -5, 0, -4, 2], play: (1.5, 0.8, 0.8) },
    Profile { name: "Buteur pivot", pos: &[Pos::BU], bias: [-11, 3, 4, -4, 4, 14], play: (1.0, 1.4, 1.2) },
    Profile { name: "Buteur de profondeur", pos: &[Pos::BU], bias: [11, 1, -5, 4, -4, -6], play: (1.2, 0.7, 0.8) },
    Profile { name: "Buteur complet", pos: &[Pos::BU], bias: [1, 2, 3, 2, 0, 2], play: (1.1, 1.0, 1.0) },
    Profile { name: "Défenseur complet", pos: &[Pos::DC], bias: [2, 0, 1, 0, 2, 2], play: (1.0, 1.0, 1.0) },
];

pub fn profile(name: &str) -> Option<&'static Profile> {
    PROFILES.iter().find(|p| p.name == name)
}

/// Profil d'un joueur dont les attributs sont déjà connus : celui dont la forme des attributs est la plus proche.
pub fn deduce_profile(pos: Pos, attrs: &[u8; 6]) -> &'static str {
    let w = crate::params::gen_weights(pos);
    let idx: Vec<usize> = (0..6).filter(|&i| w[i] > 0).collect();
    let mean = idx.iter().map(|&i| attrs[i] as f64).sum::<f64>() / idx.len() as f64;
    let mut best = ("", f64::MAX);
    for p in PROFILES.iter().filter(|p| p.pos.contains(&pos)) {
        let bm = idx.iter().map(|&i| p.bias[i] as f64).sum::<f64>() / idx.len() as f64;
        let d: f64 = idx.iter().map(|&i| (attrs[i] as f64 - mean - (p.bias[i] as f64 - bm)).powi(2)).sum();
        if d < best.1 {
            best = (p.name, d);
        }
    }
    best.0
}

/// Applique un profil à des attributs sans changer le GEN (à un point près).
pub fn apply_profile(pos: Pos, attrs: &mut [u8; 6], p: &Profile) {
    let w = crate::params::gen_weights(pos);
    let gen = |a: &[u8; 6]| a.iter().zip(w).map(|(a, w)| *a as i32 * w as i32).sum::<i32>();
    let before = gen(attrs);
    for i in 0..6 {
        attrs[i] = (attrs[i] as i32 + p.bias[i]).clamp(10, 97) as u8;
    }
    for _ in 0..3 {
        let diff = (before - gen(attrs) + 50 * (before - gen(attrs)).signum()) / 100;
        if diff == 0 {
            break;
        }
        for a in attrs.iter_mut() {
            *a = (*a as i32 + diff).clamp(10, 97) as u8;
        }
    }
}

/// Petites différences individuelles à GEN constant, pour que deux joueurs de même profil ne soient pas identiques.
pub fn vary(pos: Pos, attrs: &mut [u8; 6], rng: &mut fws_rng::Stream) {
    let mut bias = [0i32; 6];
    for b in bias.iter_mut() {
        *b = rng.below(7) as i32 - 3;
    }
    apply_profile(pos, attrs, &Profile { name: "", pos: &[], bias, play: (1.0, 1.0, 1.0) });
}

/// Postes secondaires plausibles selon le poste et le profil.
pub fn secondary(pos: Pos, prof: &str, roll: u64) -> Vec<Pos> {
    use Pos::*;
    let v: &[Pos] = match (pos, prof) {
        (G, _) => &[],
        (DC, "Défenseur relanceur") => &[MDC],
        (DC, _) => if roll % 2 == 0 { &[DD] } else { &[DG] },
        (DD, "Latéral offensif") => &[AD],
        (DD, _) => &[DC],
        (DG, "Latéral offensif") => &[AG],
        (DG, _) => &[DC],
        (MDC, "Milieu récupérateur") => &[DC, MC],
        (MDC, _) => &[MC],
        (MC, "Milieu récupérateur") => &[MDC],
        (MC, "Meneur de jeu") => &[MOC],
        (MC, _) => &[MDC, MOC],
        (MOC, "Meneur de jeu") => &[MC],
        (MOC, _) => if roll % 2 == 0 { &[AD, BU] } else { &[AG, BU] },
        (AD, "Ailier créatif") => &[MOC, AG],
        (AG, "Ailier créatif") => &[MOC, AD],
        (AD, "Ailier buteur") => &[BU],
        (AG, "Ailier buteur") => &[BU],
        (AD, _) => &[AG],
        (AG, _) => &[AD],
        (BU, "Buteur pivot") => &[],
        (BU, _) => if roll % 2 == 0 { &[AD] } else { &[AG] },
    };
    if roll % 5 == 4 { vec![] } else { v.to_vec() }
}
