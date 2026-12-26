use fws_core::WorldDay;
use serde::{Deserialize, Serialize};

pub type ClubIdx = usize;
pub type PlayerIdx = usize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Pos {
    G,
    DD,
    DC,
    DG,
    MDC,
    MC,
    MOC,
    AD,
    AG,
    BU,
}

impl Pos {
    pub const ALL: [Pos; 10] = [
        Pos::G,
        Pos::DD,
        Pos::DC,
        Pos::DG,
        Pos::MDC,
        Pos::MC,
        Pos::MOC,
        Pos::AD,
        Pos::AG,
        Pos::BU,
    ];
    pub fn parse(s: &str) -> Option<Pos> {
        Some(match s.trim().to_uppercase().as_str() {
            "G" | "GB" | "GK" => Pos::G,
            "DD" => Pos::DD,
            "DC" => Pos::DC,
            "DG" => Pos::DG,
            "MDC" => Pos::MDC,
            "MC" => Pos::MC,
            "MOC" => Pos::MOC,
            "AD" | "MD" => Pos::AD,
            "AG" | "MG" => Pos::AG,
            "BU" | "AT" | "ATT" | "ST" => Pos::BU,
            _ => return None,
        })
    }
    /// Coefficient d'adaptation d'un joueur de poste naturel `self` aligné au poste `slot` (D-48, provisoire).
    pub fn fit(self, slot: Pos) -> f64 {
        use Pos::*;
        if self == slot {
            return 1.0;
        }
        if self == G || slot == G {
            return 0.45;
        }
        let near = |a: Pos, b: Pos| {
            matches!(
                (a, b),
                (DD, DG) | (DC, DD) | (DC, DG) | (DC, MDC) | (MDC, MC) | (MC, MOC) | (MOC, AD) | (MOC, AG)
                    | (MOC, BU) | (AD, AG) | (AD, BU) | (AG, BU) | (DD, AD) | (DG, AG) | (DD, MC) | (DG, MC) | (MDC, DD) | (MDC, DG)
            )
        };
        if near(self, slot) || near(slot, self) {
            0.93
        } else if self.line() == slot.line() {
            0.85
        } else if (self.line() as i8 - slot.line() as i8).abs() == 1 {
            0.72
        } else {
            0.55
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Pos::G => "G",
            Pos::DD => "DD",
            Pos::DC => "DC",
            Pos::DG => "DG",
            Pos::MDC => "MDC",
            Pos::MC => "MC",
            Pos::MOC => "MOC",
            Pos::AD => "AD",
            Pos::AG => "AG",
            Pos::BU => "BU",
        }
    }
    pub fn line(self) -> u8 {
        match self {
            Pos::G => 0,
            Pos::DD | Pos::DC | Pos::DG => 1,
            Pos::MDC | Pos::MC | Pos::MOC => 2,
            _ => 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Provenance {
    Official,
    Generated,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Coach {
    pub name: String,
    /// 1–99, provisoire.
    pub quality: u8,
    pub provenance: Provenance,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Club {
    pub uid: String,
    pub name: String,
    pub division: String,
    pub group: String,
    pub city: String,
    pub stadium: String,
    pub capacity: u32,
    pub colors: String,
    pub reputation: u8,
    /// Solde en centimes ; peut être négatif (§55).
    pub balance: i64,
    pub controlled: bool,
    pub coach: Coach,
    pub provenance: Provenance,
    /// Points retirés par la MFA pour la saison en cours.
    pub points_penalty: i32,
    pub transfer_ban_until: i64,
    /// Dispositif choisi (clubs contrôlés) ; « 4-4-2 » par défaut.
    #[serde(default = "default_formation")]
    pub formation: String,
    /// Licence MFA ; un club sans licence ne peut pas monter.
    #[serde(default = "yes")]
    pub licence: bool,
    /// Pays (code). « MIR » = club de la pyramide de Miréva ; autre = club étranger (compétitions européennes seulement).
    #[serde(default = "mir")]
    pub country: String,
    /// Fourchette de GEN du club étranger (base mondiale), pour compléter son effectif.
    #[serde(default)]
    pub gen_range: Option<(u8, u8)>,
    /// Qualité du centre de formation (1–99).
    #[serde(default = "fifty")]
    pub academy: u8,
    /// Compositions enregistrées (club contrôlé) ; `active_lineup` est celle qui sert aux matchs.
    #[serde(default)]
    pub lineups: Vec<Lineup>,
    #[serde(default)]
    pub active_lineup: usize,
    /// 0 = club, 1 = vivier national hors compétitions, 2 = équipe nationale.
    #[serde(default)]
    pub kind: u8,
    /// Philosophie et tactiques de l'entraîneur (fichier Osiris, sinon générées).
    #[serde(default)]
    pub philosophy: String,
    #[serde(default)]
    pub tactics: Vec<String>,
    #[serde(default)]
    pub debts: Vec<crate::debts::Debt>,
    /// Palmarès : (saison, titre).
    #[serde(default)]
    pub honours: Vec<(i32, String)>,
}

pub const KIND_POOL: u8 = 1;
pub const KIND_NATION: u8 = 2;

/// Composition tactique enregistrée : onze avec leur poste, remplaçants, capitaine et tireurs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lineup {
    pub name: String,
    pub formation: String,
    pub xi: Vec<(String, Pos)>,
    pub bench: Vec<String>,
    pub captain: Option<String>,
    pub penalties: Option<String>,
    pub free_kicks: Option<String>,
    pub corners: Option<String>,
}

fn mir() -> String {
    "MIR".into()
}
fn fifty() -> u8 {
    50
}

fn yes() -> bool {
    true
}

pub fn default_formation() -> String {
    "4-4-2".into()
}

pub use crate::tactics::ALL as FORMATIONS;

/// Nombre de défenseurs, milieux, attaquants.
pub fn formation_lines(f: &str) -> [usize; 3] {
    let mut n = [0usize; 3];
    for s in crate::tactics::get(f).slots {
        if s.pos != Pos::G {
            n[s.pos.line() as usize - 1] += 1;
        }
    }
    n
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SeasonStats {
    pub apps: u16,
    pub goals: u16,
    pub assists: u16,
    pub yellows: u16,
    pub reds: u16,
    pub rating_sum: u32,
    #[serde(default)]
    pub clean_sheets: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Player {
    pub uid: String,
    pub name: String,
    pub birth: (i32, u8, u8),
    pub nationality: String,
    pub pos: Pos,
    /// vitesse, tir, passes, dribbles, défense, physique (1–99).
    pub attrs: [u8; 6],
    pub potential: u8,
    pub club: Option<ClubIdx>,
    pub contract_end_year: i32,
    /// Salaire hebdomadaire en centimes.
    pub wage: i64,
    pub form: i8,
    pub morale: i8,
    pub fatigue: u8,
    pub injured_until: i64,
    pub suspended: u8,
    pub provenance: Provenance,
    pub retired: bool,
    pub stats: SeasonStats,
    /// 0 = équipe première, 19 = U19, 17 = U17 (centre de formation).
    #[serde(default)]
    pub team: u8,
    pub career_goals: u32,
    pub career_apps: u32,
    /// GEN fixé à la main par l'EFL Manager : jamais écrasé par la progression (§28).
    pub edited: bool,
    /// Profil de jeu (« Ailier créatif »…) et postes secondaires.
    #[serde(default)]
    pub profile: String,
    #[serde(default)]
    pub alt: Vec<Pos>,
    /// Sélections nationales : carrière puis saison en cours (matchs, buts).
    #[serde(default)]
    pub caps: (u16, u16),
    #[serde(default)]
    pub caps_season: (u16, u16),
    /// Références de début de saison (GEN, valeur en centimes).
    #[serde(default)]
    pub start: (u8, i64),
    /// Passages dans d'autres clubs pendant la saison en cours, et statistiques à l'arrivée dans le club actuel.
    #[serde(default)]
    pub spells: Vec<Spell>,
    #[serde(default)]
    pub at_arrival: (u16, u16, u16),
    /// Titres collectifs : (saison, titre).
    #[serde(default)]
    pub titles: Vec<(i32, String)>,
    /// Changements de poste : (saison, ancien, nouveau).
    #[serde(default)]
    pub pos_changes: Vec<(i32, Pos, Pos)>,
    /// Écart entre le GEN fourni par la base et le GEN calculé d'après les attributs (V0.12).
    #[serde(default)]
    pub gen_adj: i8,
    /// Numéro de maillot fourni par la base (0 = non fourni).
    #[serde(default)]
    pub number: u8,
}

/// Passage dans un club au cours d'une saison.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Spell {
    pub club: String,
    pub club_uid: String,
    pub apps: u16,
    pub goals: u16,
    pub assists: u16,
}

/// Saison archivée d'un joueur (table player_season).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SeasonLine {
    pub uid: String,
    pub season: i32,
    pub club: String,
    pub club_uid: String,
    pub division: String,
    pub team: u8,
    pub pos: String,
    pub profile: String,
    pub age: i32,
    pub gen_start: u8,
    pub gen_end: u8,
    pub potential: u8,
    pub attrs: [u8; 6],
    pub value_start: i64,
    pub value_end: i64,
    pub wage: i64,
    pub apps: u16,
    pub goals: u16,
    pub assists: u16,
    pub clean_sheets: u16,
    pub yellows: u16,
    pub reds: u16,
    pub rating: f32,
    pub caps: u16,
    pub intl_goals: u16,
    pub spells: Vec<Spell>,
    pub titles: Vec<String>,
}

/// Arrondit un montant en centimes à l'euro le plus proche (aucun centime dans le jeu).
pub fn round_eur(c: i64) -> i64 {
    fws_core::Money(c).round().0
}

impl Player {
    pub fn gen(&self) -> u8 {
        let w = crate::params::gen_weights(self.pos);
        let s: u32 = self.attrs.iter().zip(w).map(|(a, w)| *a as u32 * w).sum();
        (((s + 50) / 100) as i32 + self.gen_adj as i32).clamp(1, 99) as u8
    }
    pub fn age(&self, day: WorldDay) -> i32 {
        let d = day.to_civil();
        let mut a = d.year - self.birth.0;
        if (d.month, d.day) < (self.birth.1, self.birth.2) {
            a -= 1;
        }
        a
    }
    /// Note moyenne de la saison (0 si aucun match).
    pub fn avg_rating(&self) -> f64 {
        if self.stats.apps == 0 { 0.0 } else { self.stats.rating_sum as f64 / self.stats.apps as f64 / 10.0 }
    }
    /// Notoriété 0–100 : niveau, buts en carrière, régularité (provisoire, D-46).
    pub fn fame(&self) -> f64 {
        let g = self.gen() as f64;
        let career = (self.career_goals as f64 / 4.0 + self.career_apps as f64 / 12.0).min(30.0);
        ((g - 40.0).max(0.0) * 1.1 + career).min(100.0)
    }
    /// Valeur marchande en centimes, hors contexte du club (D-46, provisoire) :
    /// GEN (courbe exponentielle), potentiel et âge, poste, performances, contrat, notoriété.
    pub fn value(&self, day: WorldDay, season_year: i32) -> i64 {
        let g = self.gen() as f64;
        let age = self.age(day) as f64;
        let pot = self.potential as f64;
        let base = ((g - 40.0) * 0.145).exp() * 100_000.0;
        let youth = if age < 24.0 { 1.0 + (pot - g).max(0.0) / 18.0 * (24.0 - age) / 8.0 } else { 1.0 };
        let old = if age > 29.0 { (1.0 - (age - 29.0) * 0.11).max(0.12) } else { 1.0 };
        let pos = match self.pos {
            Pos::G => 0.75,
            Pos::DC | Pos::DD | Pos::DG => 0.9,
            Pos::MDC | Pos::MC => 1.0,
            Pos::MOC | Pos::AD | Pos::AG => 1.1,
            Pos::BU => 1.15,
        };
        let perf = if self.stats.apps >= 5 {
            let gpm = self.stats.goals as f64 / self.stats.apps as f64;
            (1.0 + (self.avg_rating() - 6.5) * 0.08 + gpm * 0.1).clamp(0.85, 1.3)
        } else { 1.0 };
        let contract = ((self.contract_end_year - season_year).clamp(0, 5) as f64 * 0.1 + 0.5).min(1.0);
        let fame = 1.0 + (self.fame() - 40.0).max(0.0) / 100.0 * 0.6;
        let old_fame = if age > 31.0 { 1.0 + (self.fame() - 70.0).max(0.0) / 100.0 } else { 1.0 };
        round_eur((base * youth * old * old_fame * pos * perf * contract * fame * 100.0) as i64)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Competition {
    League {
        division: String,
        group: String,
        round: u16,
    },
    Cup {
        round: u8,
        leg: u8,
    },
    Playoff {
        label: String,
        leg: u8,
    },
    Friendly,
    /// Coupes d'Europe : cup 0 = Ligue des Champions, 1 = Europa League, 2 = Conférence League ;
    /// stage 0 = phase de ligue (md = journée), 1 = barrages, 2 = huitièmes, 3 = quarts, 4 = demies, 5 = finale.
    Euro {
        cup: u8,
        stage: u8,
        leg: u8,
        md: u8,
    },
    /// SuperCoupe de Miréva : match unique de fin de saison.
    SuperCup,
    /// SuperCoupe de l'UEFA : vainqueur de la Ligue des Champions contre vainqueur de l'Europa League.
    UefaSuperCup,
    /// Sélections nationales. `key` = compétition ; group = 255 hors groupes ; round = journée ou tour ; ko = élimination directe.
    Intl {
        key: String,
        name: String,
        label: String,
        group: u8,
        round: u8,
        ko: bool,
    },
}

impl Competition {
    pub fn label(&self, names: &dyn Fn(&str) -> String) -> String {
        match self {
            Competition::League {
                division,
                group,
                round,
            } => format!("{} {} · J{}", names(division), group, round),
            Competition::Cup { round, leg } => {
                if *round == 9 {
                    "Coupe de Miréva · finale".into()
                } else {
                    format!(
                        "Coupe de Miréva · tour {round} ({})",
                        if *leg == 1 { "aller" } else { "retour" }
                    )
                }
            }
            Competition::Playoff { label, leg } => format!(
                "Barrage {label} ({})",
                if *leg == 1 { "aller" } else { "retour" }
            ),
            Competition::Friendly => "Match amical".into(),
            Competition::SuperCup => "SuperCoupe de Miréva".into(),
            Competition::UefaSuperCup => "SuperCoupe de l'UEFA".into(),
            Competition::Intl { name, label, .. } => format!("{name} · {label}"),
            Competition::Euro { cup, stage, leg, md } => {
                let n = crate::euro::NAMES[*cup as usize];
                let lg = if *leg == 1 { "aller" } else { "retour" };
                match stage {
                    0 => format!("{n} · phase de ligue J{md}"),
                    1 => format!("{n} · barrages ({lg})"),
                    2 => format!("{n} · huitièmes ({lg})"),
                    3 => format!("{n} · quarts ({lg})"),
                    4 => format!("{n} · demi-finales ({lg})"),
                    _ => format!("{n} · finale"),
                }
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fixture {
    pub id: u32,
    pub day: i64,
    pub comp: Competition,
    pub home: ClubIdx,
    pub away: ClubIdx,
    pub result: Option<MatchResult>,
    /// Pour les confrontations aller-retour : identifiant de l'autre match.
    pub tie_with: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchResult {
    pub hg: u8,
    pub ag: u8,
    /// Tirs au but éventuels (domicile, extérieur).
    pub pens: Option<(u8, u8)>,
    pub extra_time: bool,
    pub stats: MatchStats,
    pub events: Vec<MatchEvent>,
    pub attendance: u32,
    pub weather: String,
    /// Titulaires des deux équipes (joueur, position x, y du dispositif), pour la 2D (V0.13).
    #[serde(default)]
    pub lineups: Vec<Vec<(PlayerIdx, u8, u8)>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MatchStats {
    pub possession_home: u8,
    pub shots: (u8, u8),
    pub on_target: (u8, u8),
    pub corners: (u8, u8),
    pub fouls: (u8, u8),
    pub offsides: (u8, u8),
    pub saves: (u8, u8),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchEvent {
    pub minute: u8,
    /// goal, shot, save, miss, yellow, red, injury, sub, offside, pen_scored, pen_missed
    pub kind: String,
    pub home_side: bool,
    pub player: Option<PlayerIdx>,
    pub other: Option<PlayerIdx>,
    /// Position du ballon pour la 2D, 0–100 dans la longueur (vers le but adverse) et la largeur.
    pub x: u8,
    pub y: u8,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StandingRow {
    pub club: ClubIdx,
    pub played: u16,
    pub won: u16,
    pub drawn: u16,
    pub lost: u16,
    pub gf: u16,
    pub ga: u16,
    pub points: i32,
    pub fair_play: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct News {
    pub day: i64,
    pub category: String,
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transfer {
    pub day: i64,
    pub player: PlayerIdx,
    pub from: Option<ClubIdx>,
    pub to: ClubIdx,
    pub fee: i64,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LedgerEntry {
    pub day: i64,
    pub club: ClubIdx,
    pub amount: i64,
    pub kind: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeasonArchive {
    pub season: i32,
    pub champions: Vec<(String, String, String)>,
    pub cup_winner: Option<String>,
    pub top_scorer: Option<(String, String, u16)>,
    pub tables: Vec<(String, String, Vec<(String, StandingRow)>)>,
    pub movements: Vec<(String, String, String, String)>,
    /// SuperCoupe : vainqueur, finaliste, score.
    #[serde(default)]
    pub supercup: Option<(String, String, String)>,
    /// Vainqueurs européens et internationaux : (compétition, vainqueur).
    #[serde(default)]
    pub others: Vec<(String, String)>,
}
