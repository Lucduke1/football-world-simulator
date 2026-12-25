//! Règlements sportifs exprimés en données, jamais en dur dans le moteur (§21, §65).
//!
//! Source : « Dossier de transmission — Pyramide, règlements sportifs et données de départ »,
//! validé par l'utilisateur le 2026-12-25 (remplace le §12 du cahier V1.1).

pub mod comparative;
pub mod pyramid;
pub mod season;

pub use comparative::{compare_across_groups, ComparativeStats};
pub use pyramid::{official_pyramid, Division, GroupSpec, Link, Promotion, Pyramid};
