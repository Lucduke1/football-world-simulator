//! Socle partagé par toutes les couches. Aucune entrée-sortie, aucune horloge système.

pub mod date;
pub mod money;
pub mod provenance;

pub use date::{CivilDate, WorldDay};
pub use money::Money;
pub use provenance::Provenance;

/// Version du moteur, enregistrée avec chaque monde et chaque événement (§118).
pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");

pub mod clock;
pub mod contracts;
