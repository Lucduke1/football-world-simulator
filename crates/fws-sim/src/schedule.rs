//! Calendrier : championnats aller-retour (méthode du cercle), coupe le mercredi, barrages en mai.
//! Dates PROVISOIRES (D-08 : repos minimal et calendrier exact non encore définis).

use fws_core::CivilDate;
#[cfg(test)]
use fws_core::WorldDay;

pub fn day_of(y: i32, m: u8, d: u8) -> i64 {
    CivilDate::new(y, m, d)
        .expect("date valide")
        .to_world_day()
        .0
}

/// Jour de la semaine, 0 = lundi.
pub fn weekday(day: i64) -> i64 {
    // 2027-07-01 est un jeudi (3).
    (day + 3).rem_euclid(7)
}

pub fn next_weekday_on_or_after(day: i64, wd: i64) -> i64 {
    day + (wd - weekday(day)).rem_euclid(7)
}

/// Paires (domicile, extérieur) par journée, pour un nombre pair d'équipes : 2(n−1) journées.
pub fn double_round_robin(n: usize) -> Vec<Vec<(usize, usize)>> {
    assert!(n % 2 == 0 && n >= 2);
    let mut rot: Vec<usize> = (1..n).collect();
    let mut first = vec![];
    for r in 0..n - 1 {
        let mut round = vec![];
        let fixed = 0usize;
        let opp = rot[0];
        round.push(if r % 2 == 0 {
            (fixed, opp)
        } else {
            (opp, fixed)
        });
        for i in 1..n / 2 {
            let a = rot[i];
            let b = rot[n - 1 - i];
            round.push(if i % 2 == 0 { (a, b) } else { (b, a) });
        }
        first.push(round);
        rot.rotate_right(1);
    }
    let second: Vec<Vec<(usize, usize)>> = first
        .iter()
        .map(|r| r.iter().map(|&(a, b)| (b, a)).collect())
        .collect();
    first.into_iter().chain(second).collect()
}

pub struct SeasonDates {
    pub league_start: i64,
    pub cup_legs: Vec<i64>,
    pub cup_final: i64,
    pub playoff_legs: (i64, i64),
    pub end: i64,
}

pub fn season_dates(year: i32) -> SeasonDates {
    let league_start = next_weekday_on_or_after(day_of(year, 8, 7), 5);
    let first_wed = next_weekday_on_or_after(day_of(year, 9, 8), 2);
    let cup_legs = (0..16)
        .map(|i| first_wed + 7 * i as i64 + if i >= 8 { 21 } else { 0 })
        .collect();
    SeasonDates {
        league_start,
        cup_legs,
        cup_final: next_weekday_on_or_after(day_of(year + 1, 5, 20), 5),
        playoff_legs: (
            next_weekday_on_or_after(day_of(year + 1, 5, 6), 2),
            next_weekday_on_or_after(day_of(year + 1, 5, 13), 2),
        ),
        end: day_of(year + 1, 7, 1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_robin_is_complete_and_balanced() {
        for n in [16, 20] {
            let rounds = double_round_robin(n);
            assert_eq!(rounds.len(), 2 * (n - 1));
            let mut pairs = std::collections::BTreeSet::new();
            for r in &rounds {
                let mut seen = std::collections::BTreeSet::new();
                for &(a, b) in r {
                    assert!(
                        seen.insert(a) && seen.insert(b),
                        "une équipe deux fois dans la même journée"
                    );
                    pairs.insert((a, b));
                }
                assert_eq!(seen.len(), n);
            }
            assert_eq!(
                pairs.len(),
                n * (n - 1),
                "chaque équipe reçoit chaque autre une fois"
            );
            for t in 0..n {
                let home = rounds.iter().flatten().filter(|p| p.0 == t).count();
                assert_eq!(home, n - 1);
            }
        }
    }
    #[test]
    fn weekdays() {
        assert_eq!(weekday(0), 3, "2027-07-01 est un jeudi");
        let s = next_weekday_on_or_after(day_of(2027, 8, 7), 5);
        assert_eq!(WorldDay(s).to_civil().to_string(), "2027-08-07");
        let d = season_dates(2027);
        assert!(d.cup_legs.iter().all(|&x| weekday(x) == 2));
        assert!(d.playoff_legs.1 < d.end && d.cup_final < d.end);
    }
}
