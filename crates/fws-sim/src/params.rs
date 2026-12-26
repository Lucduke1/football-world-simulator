//! Paramètres PROVISOIRES. Aucun n'est une règle validée : chacun attend une décision (D-08 à D-21, D-34).

/// Pondération des 6 attributs (vitesse, tir, passes, dribbles, défense, physique) pour le GEN, par poste.
/// Le fichier de l'utilisateur fournit ces 6 attributs ; la formule exacte reste la décision D-09.
pub fn gen_weights(pos: crate::Pos) -> [u32; 6] {
    use crate::Pos::*;
    match pos {
        // Gardien : plongeon, jeu à la main, jeu au pied, réflexes, positionnement (même pondération que la base Osiris).
        G => [5, 25, 15, 5, 30, 20],
        DC => [10, 0, 10, 5, 50, 25],
        DD | DG => [25, 0, 15, 10, 35, 15],
        MDC => [10, 5, 25, 10, 35, 15],
        MC => [10, 10, 35, 20, 15, 10],
        MOC => [10, 20, 30, 30, 0, 10],
        AD | AG => [30, 20, 15, 30, 0, 5],
        BU => [20, 45, 10, 15, 0, 10],
    }
}

/// Prix moyen d'un billet par niveau de division, en centimes.
pub fn ticket_price(level: u8) -> i64 {
    [0, 4500, 3200, 2200, 1500, 1100, 900, 700, 600, 500][level as usize] as i64
}
/// Droits TV mensuels par niveau, en centimes.
pub fn tv_monthly(level: u8) -> i64 {
    [
        0,
        300_000_000,
        120_000_000,
        45_000_000,
        15_000_000,
        5_000_000,
        2_000_000,
        800_000,
        400_000,
        200_000,
    ][level as usize] as i64
}
/// Prime de fin de saison au champion de chaque groupe, en centimes.
pub fn title_prize(level: u8) -> i64 {
    tv_monthly(level) * 3
}
/// Capacité de stade des clubs générés, par niveau.
pub fn generated_capacity(level: u8) -> u32 {
    [0, 40000, 25000, 15000, 9000, 6000, 4000, 2500, 1500, 800][level as usize]
}
/// Borne basse du GEN des joueurs générés par niveau (fourchette de 15 points).
/// Niveaux 2 à 9 : décision de l'utilisateur (2e : 57–72 … 9e : 22–37). Niveau 1 : même pas de 5, provisoire.
pub fn generated_level_gen(level: u8) -> i32 {
    [0, 62, 57, 52, 47, 42, 37, 32, 27, 22][level as usize]
}
/// Effectif cible d'un club.
pub const SQUAD_SIZE: usize = 25;
/// Durée maximale d'un contrat, en années (§34, règle officielle).
pub const MAX_CONTRACT_YEARS: i32 = 6;
/// Âge à partir duquel la retraite est proposée systématiquement (§34, règle officielle).
pub const RETIREMENT_PROPOSAL_AGE: i32 = 42;

/// Clubs de Miréva engagés en Europe pour la saison 2027-2028 (décision de l'utilisateur).
pub const EURO_2027: [&[&str]; 3] = [&["Immortal", "Impérial", "Valiant"], &["Paradise", "Origin"], &["Excelsior"]];
/// Taille de la phase de ligue de chaque coupe d'Europe (format réel depuis 2024 : 36 clubs).
pub const EURO_SIZE: [usize; 3] = [36, 36, 36];
/// Places réservées aux meilleurs clubs fictifs (voie des champions) en Ligue des Champions et en Europa League.
pub const EURO_CHAMPIONS_PATH: [usize; 2] = [6, 9];
/// Primes UEFA PROVISOIRES (inspirées des montants 2024-2025), en euros :
/// participation, victoire, nul, puis prime par tour atteint (barrages, huitièmes, quarts, demies, finale), victoire finale.
pub const EURO_PRIZE: [(i64, i64, i64, [i64; 5], i64); 3] = [
    (18_600_000, 2_100_000, 700_000, [1_000_000, 11_000_000, 12_500_000, 15_000_000, 18_500_000], 6_500_000),
    (4_300_000, 450_000, 150_000, [300_000, 1_750_000, 2_500_000, 2_800_000, 4_000_000], 2_000_000),
    (3_200_000, 400_000, 133_000, [200_000, 800_000, 1_300_000, 2_500_000, 4_000_000], 3_000_000),
];
/// Qualité initiale moyenne du centre de formation par niveau (provisoire).
pub fn academy_base(level: u8) -> i32 {
    [50, 80, 72, 65, 58, 52, 46, 40, 35, 30][level as usize]
}
/// Coût d'un point de qualité du centre de formation par niveau, en euros (provisoire).
pub fn academy_point_cost(level: u8) -> i64 {
    [0, 3_000_000, 1_500_000, 800_000, 400_000, 200_000, 120_000, 60_000, 40_000, 25_000][level as usize]
}

// ---------- V0.12 ----------
/// Poids de l'écart de niveau entre l'attaque et la défense adverse (1 = V0.11), PROVISOIRE.
pub const LEVEL_GAP: f64 = 3.2;
pub const POSSESSION_GAP: f64 = 1.8;
/// Probabilité de base d'un tir par minute de possession.
pub const SHOT_RATE: f64 = 0.165;
/// Plus large score possible pour une équipe (« parfois jusqu'à 12-0 »).
pub const MAX_MATCH_GOALS: u8 = 12;
/// Plafond de buts d'un joueur en club sur une saison (décision de l'utilisateur).
pub const MAX_SEASON_GOALS: u16 = 60;
/// Affiche de la SuperCoupe de l'UEFA 2027 (décision de l'utilisateur).
pub const UEFA_SUPERCUP_2027: (&str, &str) = ("Valiant", "Bayern Munich");
/// SuperCoupe de l'UEFA : primes PROVISOIRES du vainqueur et du finaliste, en euros.
pub const UEFA_SUPERCUP_PRIZE: (i64, i64) = (5_000_000, 4_000_000);

// ---------- V0.13 ----------
/// Points de GEN retirés aux joueurs des clubs étrangers (équilibrage des coupes d'Europe), PROVISOIRE.
pub const FOREIGN_MALUS: u8 = 3;
/// Nombre maximal de matchs de suspension en attente (décision de l'utilisateur).
pub const MAX_SUSPENSION: u8 = 3;
/// Probabilité de blessure par minute de match, et étendue de la durée en jours (3 à 26).
pub const INJURY_RATE: f64 = 0.0010;
pub const INJURY_SPREAD: u64 = 24;
/// Chance hebdomadaire, en période de transferts, qu'un club européen recrute dans le championnat de Miréva.
pub const FOREIGN_BUY_PERCENT: u64 = 5;
