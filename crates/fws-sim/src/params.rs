//! Paramètres PROVISOIRES. Aucun n'est une règle validée : chacun attend une décision (D-08 à D-21, D-34).

/// Pondération des 6 attributs (vitesse, tir, passes, dribbles, défense, physique) pour le GEN, par poste.
/// Le fichier de l'utilisateur fournit ces 6 attributs ; la formule exacte reste la décision D-09.
pub fn gen_weights(pos: crate::Pos) -> [u32; 6] {
    use crate::Pos::*;
    match pos {
        G => [5, 0, 10, 0, 45, 40],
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
/// GEN moyen des effectifs générés, par niveau.
pub fn generated_level_gen(level: u8) -> i32 {
    [0, 76, 70, 65, 61, 57, 53, 49, 45, 41][level as usize]
}
/// Effectif cible d'un club.
pub const SQUAD_SIZE: usize = 25;
/// Durée maximale d'un contrat, en années (§34, règle officielle).
pub const MAX_CONTRACT_YEARS: i32 = 6;
/// Âge à partir duquel la retraite est proposée systématiquement (§34, règle officielle).
pub const RETIREMENT_PROPOSAL_AGE: i32 = 42;
