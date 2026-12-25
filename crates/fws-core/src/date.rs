//! Dates de monde. Le jour 0 est le 1er juillet 2027 (§8).
//! Tous les calculs et index utilisent `WorldDay` ; la date civile sert à l'affichage.

use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct WorldDay(pub i64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct CivilDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

/// Nombre de jours depuis le 1970-01-01 (algorithme de Howard Hinnant, exact, sans flottant).
fn days_from_civil(y: i32, m: u8, d: u8) -> i64 {
    let y = if m <= 2 { y - 1 } else { y } as i64;
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m = m as i64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

pub(crate) fn civil_from_unix_days(z: i64) -> CivilDate {
    civil_from_days(z)
}

fn civil_from_days(z: i64) -> CivilDate {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u8;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u8;
    CivilDate {
        year: (if m <= 2 { y + 1 } else { y }) as i32,
        month: m,
        day: d,
    }
}

const EPOCH: CivilDate = CivilDate {
    year: 2027,
    month: 7,
    day: 1,
};

impl CivilDate {
    pub fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        if !(1..=12).contains(&month) || day == 0 {
            return None;
        }
        let c = CivilDate { year, month, day };
        // Validation par aller-retour : rejette le 30 février, etc.
        if civil_from_days(days_from_civil(year, month, day)) == c {
            Some(c)
        } else {
            None
        }
    }
    /// Date civile d'un nombre de jours depuis le 1970-01-01.
    pub fn from_unix_days(days: i64) -> Self {
        civil_from_days(days)
    }
    pub fn to_world_day(self) -> WorldDay {
        WorldDay(
            days_from_civil(self.year, self.month, self.day)
                - days_from_civil(EPOCH.year, EPOCH.month, EPOCH.day),
        )
    }
}

impl WorldDay {
    pub const START: WorldDay = WorldDay(0);
    pub fn to_civil(self) -> CivilDate {
        civil_from_days(days_from_civil(EPOCH.year, EPOCH.month, EPOCH.day) + self.0)
    }
}

impl fmt::Display for CivilDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day_zero_is_first_of_july_2027() {
        assert_eq!(
            WorldDay::START.to_civil(),
            CivilDate {
                year: 2027,
                month: 7,
                day: 1
            }
        );
    }

    #[test]
    fn round_trip_over_two_centuries() {
        // Couvre 2027 → 2227 : aucune limite artificielle (§9).
        for d in (-1000..73_000).step_by(7) {
            let w = WorldDay(d);
            assert_eq!(w.to_civil().to_world_day(), w);
        }
    }

    #[test]
    fn known_dates() {
        assert_eq!(
            CivilDate::new(2028, 6, 30).unwrap().to_world_day(),
            WorldDay(365)
        ); // 2028 bissextile
        assert_eq!(
            CivilDate::new(2101, 7, 1)
                .unwrap()
                .to_world_day()
                .to_civil()
                .to_string(),
            "2101-07-01"
        );
        assert!(CivilDate::new(2027, 2, 29).is_none());
        assert!(CivilDate::new(2028, 2, 29).is_some());
    }
}
