//! Entrée de calendrier (§11) : ce qui est prévu à une date.
//! Seule la MFA peut reporter un match (§236) : un report est un changement de `day`
//! enregistré avec sa décision, jamais une modification silencieuse.

use crate::WorldDay;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CalendarKind {
    Match,
    Training,
    TransferWindowOpen,
    TransferWindowClose,
    InternationalBreak,
    Meeting,
    PressConference,
    InstitutionalEvent,
    ContractDeadline,
    SeasonBoundary,
}

impl CalendarKind {
    pub const ALL: [CalendarKind; 10] = [
        Self::Match,
        Self::Training,
        Self::TransferWindowOpen,
        Self::TransferWindowClose,
        Self::InternationalBreak,
        Self::Meeting,
        Self::PressConference,
        Self::InstitutionalEvent,
        Self::ContractDeadline,
        Self::SeasonBoundary,
    ];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Match => "match",
            Self::Training => "training",
            Self::TransferWindowOpen => "transfer_window_open",
            Self::TransferWindowClose => "transfer_window_close",
            Self::InternationalBreak => "international_break",
            Self::Meeting => "meeting",
            Self::PressConference => "press_conference",
            Self::InstitutionalEvent => "institutional_event",
            Self::ContractDeadline => "contract_deadline",
            Self::SeasonBoundary => "season_boundary",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.as_str() == s)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalendarEntry {
    pub uid: String,
    pub day: WorldDay,
    /// Minute du jour (0–1439) ; `None` pour un événement sans horaire.
    pub minute: Option<u16>,
    pub kind: CalendarKind,
    pub title: String,
    /// Entités concernées (clubs, compétition…), par identifiant stable.
    pub entity_uids: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kinds_round_trip() {
        for k in CalendarKind::ALL {
            assert_eq!(CalendarKind::parse(k.as_str()), Some(k));
        }
        assert_eq!(CalendarKind::parse("inconnu"), None);
    }
}
