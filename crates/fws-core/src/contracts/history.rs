//! Corrections historiques (décision D-33) : seule la MFA corrige une donnée d'une saison jouée ;
//! l'ancienne valeur reste visible, la raison est obligatoire, et les agrégats concernés
//! (classements, records) doivent être recalculés par le module propriétaire de la donnée.

use crate::WorldDay;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Correction {
    pub uid: String,
    /// Jour de monde où la correction est décidée.
    pub decided_on: WorldDay,
    pub decided_by_role: String,
    pub entity: String,
    pub entity_uid: String,
    pub field: String,
    pub old_value: String,
    pub new_value: String,
    pub reason: String,
    /// Agrégats à recalculer à la suite de la correction (ex. `standing/kings-league/2031`).
    pub recompute: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CorrectionError {
    #[error("seule la MFA peut corriger le passé (rôle reçu : {0})")]
    NotMfa(String),
    #[error("une correction doit indiquer sa raison")]
    NoReason,
    #[error("la nouvelle valeur est identique à l'ancienne")]
    NoChange,
}

impl Correction {
    pub fn validate(&self) -> Result<(), CorrectionError> {
        if self.decided_by_role != "mfa" {
            return Err(CorrectionError::NotMfa(self.decided_by_role.clone()));
        }
        if self.reason.trim().is_empty() {
            return Err(CorrectionError::NoReason);
        }
        if self.old_value == self.new_value {
            return Err(CorrectionError::NoChange);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn c() -> Correction {
        Correction {
            uid: "corr-1".into(),
            decided_on: WorldDay(400),
            decided_by_role: "mfa".into(),
            entity: "fixture".into(),
            entity_uid: "fx-1".into(),
            field: "home_goals".into(),
            old_value: "2".into(),
            new_value: "3".into(),
            reason: "Erreur de saisie".into(),
            recompute: vec!["standing/kings-league/2027".into()],
        }
    }
    #[test]
    fn rules_of_d33() {
        assert_eq!(c().validate(), Ok(()));
        let mut x = c();
        x.decided_by_role = "president".into();
        assert!(matches!(x.validate(), Err(CorrectionError::NotMfa(_))));
        let mut x = c();
        x.reason = "  ".into();
        assert_eq!(x.validate(), Err(CorrectionError::NoReason));
        let mut x = c();
        x.new_value = "2".into();
        assert_eq!(x.validate(), Err(CorrectionError::NoChange));
    }
}
