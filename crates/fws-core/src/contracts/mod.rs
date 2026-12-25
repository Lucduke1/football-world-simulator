//! Contrats d'interface (§116) : la forme des données que les modules futurs échangeront.
//!
//! Ils sont figés dès la V0.2 parce que presque tous les niveaux supérieurs les lisent
//! (audit, section « Dépendances entre modules »). Leurs fonctionnalités complètes arrivent plus tard.

pub mod calendar;
pub mod event;
pub mod history;
pub mod rules;

pub use calendar::{CalendarEntry, CalendarKind};
pub use event::{EventEnvelope, EventKey, Priority};
pub use history::{Correction, CorrectionError};
pub use rules::{applicable_version, RulesError, RulesetVersion};
