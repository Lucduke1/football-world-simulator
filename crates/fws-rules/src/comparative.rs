//! Classement comparatif d'équipes de groupes différents (dossier, section 4) :
//! 1) points par match ; 2) différence de buts par match ; 3) buts marqués par match ;
//! 4) victoires par match ; 5) classement fair-play ; 6) tirage au sort.
//!
//! Les ratios sont comparés exactement, par produits croisés d'entiers : aucun arrondi.

use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComparativeStats {
    pub club_uid: String,
    pub played: u32,
    pub points: i64,
    pub goal_difference: i64,
    pub goals_for: i64,
    pub wins: i64,
    /// Points de pénalité fair-play : plus petit = meilleur. Barème à définir avec la discipline.
    pub fair_play_points: i64,
    /// Valeur de tirage au sort, tirée d'un flux reproductible : plus grand = meilleur.
    pub draw_lot: u64,
}

/// Compare a/pa et b/pb sans division : a·pb contre b·pa (pa, pb > 0).
fn per_match(a: i64, pa: u32, b: i64, pb: u32) -> Ordering {
    let pa = pa.max(1) as i128;
    let pb = pb.max(1) as i128;
    (a as i128 * pb).cmp(&(b as i128 * pa))
}

/// `Ordering::Less` quand `a` est MIEUX classé que `b` (pour trier du meilleur au moins bon).
pub fn compare_across_groups(a: &ComparativeStats, b: &ComparativeStats) -> Ordering {
    per_match(b.points, b.played, a.points, a.played)
        .then_with(|| per_match(b.goal_difference, b.played, a.goal_difference, a.played))
        .then_with(|| per_match(b.goals_for, b.played, a.goals_for, a.played))
        .then_with(|| per_match(b.wins, b.played, a.wins, a.played))
        .then_with(|| a.fair_play_points.cmp(&b.fair_play_points))
        .then_with(|| b.draw_lot.cmp(&a.draw_lot))
        .then_with(|| a.club_uid.cmp(&b.club_uid))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[allow(clippy::too_many_arguments)]
    fn s(
        uid: &str,
        played: u32,
        points: i64,
        gd: i64,
        gf: i64,
        wins: i64,
        fp: i64,
        lot: u64,
    ) -> ComparativeStats {
        ComparativeStats {
            club_uid: uid.into(),
            played,
            points,
            goal_difference: gd,
            goals_for: gf,
            wins,
            fair_play_points: fp,
            draw_lot: lot,
        }
    }

    #[test]
    fn ratios_do_not_favour_bigger_groups() {
        // 60 points en 38 matchs (1,58/match) contre 50 points en 30 matchs (1,67/match) : le second passe devant.
        let big = s("a", 38, 60, 0, 0, 0, 0, 0);
        let small = s("b", 30, 50, 0, 0, 0, 0, 0);
        assert_eq!(compare_across_groups(&small, &big), Ordering::Less);
    }

    #[test]
    fn criteria_apply_in_order() {
        let base = s("a", 30, 60, 10, 40, 18, 5, 1);
        let mut v = [
            s("gd", 30, 60, 12, 30, 15, 9, 0),
            s("gf", 30, 60, 10, 45, 15, 9, 0),
            s("wins", 30, 60, 10, 40, 19, 9, 0),
            s("fp", 30, 60, 10, 40, 18, 2, 0),
            s("lot", 30, 60, 10, 40, 18, 5, 9),
            base,
        ];
        v.sort_by(compare_across_groups);
        let order: Vec<_> = v.iter().map(|x| x.club_uid.as_str()).collect();
        assert_eq!(order, vec!["gd", "gf", "wins", "fp", "lot", "a"]);
    }

    #[test]
    fn exact_ratio_ties_go_to_the_next_criterion() {
        // 2 points/match exactement dans les deux cas : on passe à la différence de buts.
        let a = s("a", 30, 60, 30, 0, 0, 0, 0);
        let b = s("b", 38, 76, 39, 0, 0, 0, 0); // 39/38 > 30/30
        assert_eq!(compare_across_groups(&b, &a), Ordering::Less);
    }
}
