//! Monde simulé de Miréva. Pur : aucune entrée-sortie, aucune horloge, aucun aléa global.
//! Toute aléa vient de flux nommés dérivés de la graine du monde (§118).
//!
//! Valeurs PROVISOIRES (non validées par l'utilisateur, toutes regroupées dans `params.rs`) :
//! barèmes financiers, formule du GEN, progression, retraites, probabilités du moteur de match.

pub mod academy;
pub mod engine;
pub mod awards;
pub mod deals;
pub mod euro;
pub mod lineup;
pub mod world_base;
pub mod mfa;
pub mod generate;
pub mod model;
pub mod names;
pub mod params;
pub mod schedule;
pub mod world;

pub use model::*;
pub use world::{AdvanceReport, World};
