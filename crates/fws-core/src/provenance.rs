//! Provenance d'un monde (§121) : un monde officiel ne contient jamais de données synthétiques.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Provenance {
    /// Monde principal, construit à partir des données officielles fournies.
    Official,
    /// Monde de développement ou de test, données synthétiques clairement identifiées.
    Synthetic,
    /// Bac à sable, isolé du monde principal (§98).
    Sandbox,
}

impl Provenance {
    pub fn as_str(self) -> &'static str {
        match self {
            Provenance::Official => "official",
            Provenance::Synthetic => "synthetic",
            Provenance::Sandbox => "sandbox",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "official" => Some(Self::Official),
            "synthetic" => Some(Self::Synthetic),
            "sandbox" => Some(Self::Sandbox),
            _ => None,
        }
    }
}
