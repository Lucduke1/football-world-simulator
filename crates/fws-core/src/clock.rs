//! Horodatage réel (UTC) pour les journaux et la gestion des fichiers de sauvegarde.
//! Le moteur de simulation ne l'utilise JAMAIS : il ne connaît que le temps du monde (§118).

use crate::date::civil_from_unix_days;

/// Secondes depuis le 1970-01-01 UTC.
pub fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Format ISO 8601 UTC, par exemple `2026-12-25T02:33:00Z`.
pub fn iso_utc(unix_secs: i64) -> String {
    let days = unix_secs.div_euclid(86_400);
    let rem = unix_secs.rem_euclid(86_400);
    let d = civil_from_unix_days(days);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        d.year,
        d.month,
        d.day,
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

pub fn iso_now() -> String {
    iso_utc(unix_now())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn iso_format() {
        assert_eq!(iso_utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(iso_utc(1_798_165_980), "2026-12-25T02:33:00Z");
    }
}
