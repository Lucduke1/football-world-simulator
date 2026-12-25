//! Passage d'une saison à la suivante pour la pyramide : qui monte, qui descend, et dans quel groupe.
//!
//! Règle de placement (décision de l'utilisateur, 2026-12-25) : les clubs qui restent dans leur
//! division gardent leur groupe ; les arrivants (promus et relégués) sont tirés au sort entre les
//! places libres, à partir d'un flux pseudo-aléatoire reproductible.
//!
//! La MFA garde le pouvoir de valider ou d'annuler une montée (§14) : cette fonction produit la
//! *proposition* sportive, que le module MFA validera.

use crate::comparative::{compare_across_groups, ComparativeStats};
use crate::pyramid::{Promotion, Pyramid};
use fws_rng::Stream;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type ClubUid = String;
/// (identifiant de division, lettre de groupe)
pub type Slot = (String, String);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    Relegated,
    PromotedDirect,
    PromotedBestAcrossGroups,
    PromotedPlayoff,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Movement {
    pub club: ClubUid,
    pub from: Slot,
    pub to: Slot,
    pub reason: Reason,
}

/// Une confrontation de barrage : `home_second_leg` est le mieux classé, qui reçoit au retour.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayoffTie {
    pub home_second_leg: ClubUid,
    pub other: ClubUid,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeasonError {
    MissingRanking(Slot),
    WrongRankingSize {
        slot: Slot,
        expected: usize,
        got: usize,
    },
    BadPlayoffWinner(PlayoffTie, ClubUid),
    MissingStats(ClubUid),
}

pub struct SeasonInput<'a> {
    pub pyramid: &'a Pyramid,
    /// Classement final de chaque groupe, du 1er au dernier.
    pub rankings: &'a BTreeMap<Slot, Vec<ClubUid>>,
    /// Statistiques pour le classement comparatif entre groupes.
    pub stats: &'a BTreeMap<ClubUid, ComparativeStats>,
}

/// Les barrages à jouer pour cette fin de saison, dans un ordre stable.
pub fn playoff_ties(input: &SeasonInput) -> Result<Vec<PlayoffTie>, SeasonError> {
    let mut ties = vec![];
    for l in &input.pyramid.links {
        let lo = input.pyramid.division(&l.lower).expect("pyramide validée");
        for p in &l.promotion {
            match p {
                Promotion::PlayoffInGroup { pairs } => {
                    for g in &lo.groups {
                        let r = ranking(input, &lo.id, &g.letter, g.size)?;
                        for (a, b) in pairs {
                            ties.push(PlayoffTie {
                                home_second_leg: r[*a as usize - 1].clone(),
                                other: r[*b as usize - 1].clone(),
                            });
                        }
                    }
                }
                Promotion::PlayoffAcrossGroups { position, pairs } => {
                    let ranked = compared(input, &lo.id, *position)?;
                    for (a, b) in pairs {
                        ties.push(PlayoffTie {
                            home_second_leg: ranked[*a as usize - 1].clone(),
                            other: ranked[*b as usize - 1].clone(),
                        });
                    }
                }
                _ => {}
            }
        }
    }
    Ok(ties)
}

fn ranking<'a>(
    input: &'a SeasonInput,
    div: &str,
    group: &str,
    size: u16,
) -> Result<&'a Vec<ClubUid>, SeasonError> {
    let slot = (div.to_string(), group.to_string());
    let r = input
        .rankings
        .get(&slot)
        .ok_or_else(|| SeasonError::MissingRanking(slot.clone()))?;
    if r.len() != size as usize {
        return Err(SeasonError::WrongRankingSize {
            slot,
            expected: size as usize,
            got: r.len(),
        });
    }
    Ok(r)
}

/// Clubs classés à `position` dans chaque groupe de la division, ordonnés par classement comparatif.
fn compared(input: &SeasonInput, div: &str, position: u16) -> Result<Vec<ClubUid>, SeasonError> {
    let d = input.pyramid.division(div).expect("pyramide validée");
    let mut v = vec![];
    for g in &d.groups {
        let club = ranking(input, div, &g.letter, g.size)?[position as usize - 1].clone();
        v.push(
            input
                .stats
                .get(&club)
                .cloned()
                .ok_or(SeasonError::MissingStats(club))?,
        );
    }
    v.sort_by(compare_across_groups);
    Ok(v.into_iter().map(|s| s.club_uid).collect())
}

/// Calcule la répartition de la saison suivante.
/// `winners` : vainqueur de chaque barrage renvoyé par [`playoff_ties`], dans le même ordre.
pub fn next_season(
    input: &SeasonInput,
    winners: &[ClubUid],
    draw: &mut Stream,
) -> Result<(BTreeMap<ClubUid, Slot>, Vec<Movement>), SeasonError> {
    let ties = playoff_ties(input)?;
    for (t, w) in ties.iter().zip(winners) {
        if w != &t.home_second_leg && w != &t.other {
            return Err(SeasonError::BadPlayoffWinner(t.clone(), w.clone()));
        }
    }
    let mut tie_iter = ties.iter().zip(winners.iter());

    // Position de départ de chaque club.
    let mut current: BTreeMap<ClubUid, Slot> = BTreeMap::new();
    for (slot, clubs) in input.rankings {
        for c in clubs {
            current.insert(c.clone(), slot.clone());
        }
    }

    // Destinations : (club, division cible, raison).
    let mut leaving: Vec<(ClubUid, String, Reason)> = vec![];
    for l in &input.pyramid.links {
        let up = input.pyramid.division(&l.upper).expect("pyramide validée");
        let lo = input.pyramid.division(&l.lower).expect("pyramide validée");
        for g in &up.groups {
            let r = ranking(input, &up.id, &g.letter, g.size)?;
            for p in &l.relegated_positions {
                leaving.push((r[*p as usize - 1].clone(), lo.id.clone(), Reason::Relegated));
            }
        }
        for p in &l.promotion {
            match p {
                Promotion::DirectPerGroup { positions } => {
                    for g in &lo.groups {
                        let r = ranking(input, &lo.id, &g.letter, g.size)?;
                        for pos in positions {
                            leaving.push((
                                r[*pos as usize - 1].clone(),
                                up.id.clone(),
                                Reason::PromotedDirect,
                            ));
                        }
                    }
                }
                Promotion::BestAcrossGroups { position, count } => {
                    for c in compared(input, &lo.id, *position)?
                        .into_iter()
                        .take(*count as usize)
                    {
                        leaving.push((c, up.id.clone(), Reason::PromotedBestAcrossGroups));
                    }
                }
                Promotion::PlayoffInGroup { pairs } => {
                    for _ in 0..pairs.len() * lo.groups.len() {
                        let (_, w) = tie_iter.next().expect("un vainqueur par barrage");
                        leaving.push((w.clone(), up.id.clone(), Reason::PromotedPlayoff));
                    }
                }
                Promotion::PlayoffAcrossGroups { pairs, .. } => {
                    for _ in 0..pairs.len() {
                        let (_, w) = tie_iter.next().expect("un vainqueur par barrage");
                        leaving.push((w.clone(), up.id.clone(), Reason::PromotedPlayoff));
                    }
                }
            }
        }
    }

    // Places libres par division, puis tirage des arrivants entre ces places.
    let mut next = current.clone();
    let mut movements = vec![];
    for d in &input.pyramid.divisions {
        let mut arrivals: Vec<&(ClubUid, String, Reason)> =
            leaving.iter().filter(|(_, to, _)| to == &d.id).collect();
        arrivals.sort_by(|a, b| a.0.cmp(&b.0));
        let departing: Vec<&ClubUid> = leaving
            .iter()
            .map(|(c, _, _)| c)
            .filter(|c| current.get(*c).map(|s| &s.0) == Some(&d.id))
            .collect();
        let mut free: Vec<String> = vec![];
        for g in &d.groups {
            let staying = current
                .iter()
                .filter(|(c, s)| s.0 == d.id && s.1 == g.letter && !departing.contains(c))
                .count();
            for _ in staying..g.size as usize {
                free.push(g.letter.clone());
            }
        }
        draw.shuffle(&mut arrivals);
        assert_eq!(
            free.len(),
            arrivals.len(),
            "{} : places libres et arrivants doivent correspondre",
            d.id
        );
        for ((club, to, reason), letter) in arrivals.into_iter().zip(free) {
            let from = current[club].clone();
            let dest = (to.clone(), letter);
            next.insert(club.clone(), dest.clone());
            movements.push(Movement {
                club: club.clone(),
                from,
                to: dest,
                reason: reason.clone(),
            });
        }
    }
    movements.sort_by(|a, b| a.club.cmp(&b.club));
    Ok((next, movements))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pyramid::official_pyramid;
    use fws_rng::WorldSeed;

    /// Répartition initiale : 512 clubs fictifs, pour les tests uniquement.
    fn initial(p: &Pyramid) -> BTreeMap<ClubUid, Slot> {
        let mut m = BTreeMap::new();
        let mut n = 0;
        for d in &p.divisions {
            for g in &d.groups {
                for _ in 0..g.size {
                    n += 1;
                    m.insert(format!("club-{n:03}"), (d.id.clone(), g.letter.clone()));
                }
            }
        }
        m
    }

    /// Classements aléatoires et statistiques aléatoires, reproductibles.
    fn random_season(
        assign: &BTreeMap<ClubUid, Slot>,
        s: &mut Stream,
    ) -> (
        BTreeMap<Slot, Vec<ClubUid>>,
        BTreeMap<ClubUid, ComparativeStats>,
    ) {
        let mut rankings: BTreeMap<Slot, Vec<ClubUid>> = BTreeMap::new();
        for (c, slot) in assign {
            rankings.entry(slot.clone()).or_default().push(c.clone());
        }
        let mut stats = BTreeMap::new();
        for clubs in rankings.values_mut() {
            s.shuffle(clubs);
            for c in clubs.iter() {
                let played = if clubs.len() == 20 { 38 } else { 30 };
                stats.insert(
                    c.clone(),
                    ComparativeStats {
                        club_uid: c.clone(),
                        played,
                        points: s.below(90) as i64,
                        goal_difference: s.below(60) as i64 - 30,
                        goals_for: s.below(80) as i64,
                        wins: s.below(28) as i64,
                        fair_play_points: s.below(40) as i64,
                        draw_lot: s.next_u64(),
                    },
                );
            }
        }
        (rankings, stats)
    }

    /// Test demandé par le dossier (section 11) : effectifs constants après chaque saison,
    /// autant de montées que de descentes sur chaque liaison, sur 74 saisons et plusieurs graines.
    #[test]
    fn group_sizes_stay_constant_over_74_seasons() {
        let p = official_pyramid();
        p.validate().unwrap();
        for seed in [1u64, 2027, 99_999] {
            let mut assign = initial(&p);
            let mut rng = WorldSeed(seed).stream("test/pyramid");
            for season in 0..74 {
                let (rankings, stats) = random_season(&assign, &mut rng);
                let input = SeasonInput {
                    pyramid: &p,
                    rankings: &rankings,
                    stats: &stats,
                };
                let ties = playoff_ties(&input).unwrap();
                assert_eq!(
                    ties.len(),
                    2 + 1 + 2,
                    "barrages : KL 2, Prince's 1, National 2"
                );
                let winners: Vec<_> = ties
                    .iter()
                    .map(|t| {
                        if rng.below(2) == 0 {
                            t.home_second_leg.clone()
                        } else {
                            t.other.clone()
                        }
                    })
                    .collect();
                let mut draw = WorldSeed(seed).stream(&format!("groups/{season}"));
                let (next, moves) = next_season(&input, &winners, &mut draw).unwrap();

                assert_eq!(
                    next.len(),
                    512,
                    "graine {seed}, saison {season} : clubs perdus ou dupliqués"
                );
                for d in &p.divisions {
                    for g in &d.groups {
                        let n = next
                            .values()
                            .filter(|s| s.0 == d.id && s.1 == g.letter)
                            .count();
                        assert_eq!(
                            n, g.size as usize,
                            "graine {seed}, saison {season}, {} {}",
                            d.id, g.letter
                        );
                    }
                }
                for l in &p.links {
                    let down = moves
                        .iter()
                        .filter(|m| m.from.0 == l.upper && m.to.0 == l.lower)
                        .count();
                    let up = moves
                        .iter()
                        .filter(|m| m.from.0 == l.lower && m.to.0 == l.upper)
                        .count();
                    assert_eq!(down, up, "{} ↔ {}", l.upper, l.lower);
                }
                for w in &winners {
                    assert!(
                        moves
                            .iter()
                            .any(|m| &m.club == w && m.reason == Reason::PromotedPlayoff),
                        "vainqueur de barrage non promu"
                    );
                }
                // Les clubs qui restent ne changent pas de groupe.
                for (c, s) in &assign {
                    if !moves.iter().any(|m| &m.club == c) {
                        assert_eq!(&next[c], s);
                    }
                }
                assign = next;
            }
        }
    }

    #[test]
    fn same_seed_same_groups() {
        let p = official_pyramid();
        let assign = initial(&p);
        let run = || {
            let mut rng = WorldSeed(5).stream("test/pyramid");
            let (rankings, stats) = random_season(&assign, &mut rng);
            let input = SeasonInput {
                pyramid: &p,
                rankings: &rankings,
                stats: &stats,
            };
            let ties = playoff_ties(&input).unwrap();
            let winners: Vec<_> = ties.iter().map(|t| t.home_second_leg.clone()).collect();
            next_season(&input, &winners, &mut WorldSeed(5).stream("groups/0")).unwrap()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn the_last_level_never_relegates_and_best_second_of_national_goes_up() {
        let p = official_pyramid();
        let assign = initial(&p);
        let mut rng = WorldSeed(3).stream("t");
        let (rankings, mut stats) = random_season(&assign, &mut rng);
        // Le 2e du groupe B de National a le meilleur ratio de points.
        let second_b = rankings[&("national".to_string(), "B".to_string())][1].clone();
        stats.get_mut(&second_b).unwrap().points = 10_000;
        let input = SeasonInput {
            pyramid: &p,
            rankings: &rankings,
            stats: &stats,
        };
        let ties = playoff_ties(&input).unwrap();
        let winners: Vec<_> = ties.iter().map(|t| t.other.clone()).collect();
        let (_, moves) = next_season(&input, &winners, &mut WorldSeed(3).stream("g")).unwrap();
        assert!(moves.iter().any(|m| m.club == second_b
            && m.reason == Reason::PromotedBestAcrossGroups
            && m.to.0 == "pro-league"));
        assert!(moves
            .iter()
            .all(|m| !(m.from.0 == "regional-3" && m.reason == Reason::Relegated)));
    }

    #[test]
    fn playoff_seeding_follows_the_dossier() {
        let p = official_pyramid();
        let assign = initial(&p);
        let (rankings, stats) = random_season(&assign, &mut WorldSeed(8).stream("t"));
        let input = SeasonInput {
            pyramid: &p,
            rankings: &rankings,
            stats: &stats,
        };
        let ties = playoff_ties(&input).unwrap();
        let kl = &rankings[&("princes-league".to_string(), "A".to_string())];
        assert_eq!(
            (ties[0].home_second_leg.clone(), ties[0].other.clone()),
            (kl[1].clone(), kl[4].clone()),
            "2e contre 5e"
        );
        assert_eq!(
            (ties[1].home_second_leg.clone(), ties[1].other.clone()),
            (kl[2].clone(), kl[3].clone()),
            "3e contre 4e"
        );
        let bad = vec!["club-inconnu".to_string(); ties.len()];
        assert!(matches!(
            next_season(&input, &bad, &mut WorldSeed(1).stream("g")),
            Err(SeasonError::BadPlayoffWinner(..))
        ));
    }
}
