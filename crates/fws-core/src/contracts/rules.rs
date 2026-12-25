//! Règlements versionnés (§21, §65, §117) : chaque version a une date d'effet.
//! Le moteur demande toujours « quel règlement s'applique ce jour-là », jamais « le règlement actuel ».
//! Une compétition historique reste ainsi jugée selon le règlement de son époque (§435).

use crate::WorldDay;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RulesetVersion {
    /// Règlement concerné, par exemple `division/kings-league` ou `cup/national`.
    pub ruleset_id: String,
    pub version: u32,
    /// Premier jour d'application, inclus.
    pub effective_from: WorldDay,
    /// Dernier jour d'application, inclus ; `None` = toujours en vigueur.
    pub effective_to: Option<WorldDay>,
    /// Paramètres du règlement. Leur schéma est défini module par module.
    pub params_json: String,
    /// Rôle qui a établi cette version : seule la MFA modifie les règlements (§12, §435).
    pub decided_by_role: String,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RulesError {
    #[error("seule la MFA peut établir un règlement (rôle reçu : {0})")]
    NotMfa(String),
    #[error("la version {new} chevauche la version {existing} du même règlement")]
    Overlap { new: u32, existing: u32 },
    #[error("plage de dates invalide")]
    BadRange,
}

impl RulesetVersion {
    pub fn covers(&self, day: WorldDay) -> bool {
        day >= self.effective_from && self.effective_to.is_none_or(|end| day <= end)
    }

    /// Vérifie qu'une nouvelle version peut être ajoutée sans ambiguïté.
    pub fn validate_against(&self, existing: &[RulesetVersion]) -> Result<(), RulesError> {
        if self.decided_by_role != "mfa" {
            return Err(RulesError::NotMfa(self.decided_by_role.clone()));
        }
        if let Some(end) = self.effective_to {
            if end < self.effective_from {
                return Err(RulesError::BadRange);
            }
        }
        for e in existing.iter().filter(|e| e.ruleset_id == self.ruleset_id) {
            let a_end = self.effective_to.unwrap_or(WorldDay(i64::MAX));
            let b_end = e.effective_to.unwrap_or(WorldDay(i64::MAX));
            if self.effective_from <= b_end && e.effective_from <= a_end {
                return Err(RulesError::Overlap {
                    new: self.version,
                    existing: e.version,
                });
            }
        }
        Ok(())
    }
}

/// La version d'un règlement applicable à un jour donné, s'il y en a une.
pub fn applicable_version<'a>(
    versions: &'a [RulesetVersion],
    ruleset_id: &str,
    day: WorldDay,
) -> Option<&'a RulesetVersion> {
    versions
        .iter()
        .filter(|v| v.ruleset_id == ruleset_id && v.covers(day))
        .max_by_key(|v| v.version)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(version: u32, from: i64, to: Option<i64>) -> RulesetVersion {
        RulesetVersion {
            ruleset_id: "division/test".into(),
            version,
            effective_from: WorldDay(from),
            effective_to: to.map(WorldDay),
            params_json: format!("{{\"v\":{version}}}"),
            decided_by_role: "mfa".into(),
        }
    }

    #[test]
    fn the_rule_of_the_day_applies_not_the_current_one() {
        let all = vec![v(1, 0, Some(364)), v(2, 365, None)];
        assert_eq!(
            applicable_version(&all, "division/test", WorldDay(100))
                .unwrap()
                .version,
            1
        );
        assert_eq!(
            applicable_version(&all, "division/test", WorldDay(365))
                .unwrap()
                .version,
            2
        );
        assert_eq!(
            applicable_version(&all, "division/test", WorldDay(20_000))
                .unwrap()
                .version,
            2
        );
        assert!(applicable_version(&all, "division/test", WorldDay(-1)).is_none());
        assert!(applicable_version(&all, "autre", WorldDay(10)).is_none());
    }

    #[test]
    fn only_mfa_and_no_overlap() {
        let all = vec![v(1, 0, Some(364))];
        assert_eq!(v(2, 365, None).validate_against(&all), Ok(()));
        assert_eq!(
            v(2, 300, None).validate_against(&all),
            Err(RulesError::Overlap {
                new: 2,
                existing: 1
            })
        );
        let mut p = v(2, 365, None);
        p.decided_by_role = "president".into();
        assert!(matches!(
            p.validate_against(&all),
            Err(RulesError::NotMfa(_))
        ));
        assert_eq!(
            v(2, 10, Some(5)).validate_against(&[]),
            Err(RulesError::BadRange)
        );
    }
}
