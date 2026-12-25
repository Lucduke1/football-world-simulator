//! Pyramide nationale de Miréva : 9 niveaux, 30 groupes, 512 clubs.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupSpec {
    /// Lettre du groupe : A, B, C…
    pub letter: String,
    pub size: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Division {
    pub level: u8,
    /// Identifiant stable, par exemple `kings-league`.
    pub id: String,
    pub name: String,
    pub groups: Vec<GroupSpec>,
}

impl Division {
    pub fn club_count(&self) -> u32 {
        self.groups.iter().map(|g| g.size as u32).sum()
    }
    pub fn group(&self, letter: &str) -> Option<&GroupSpec> {
        self.groups.iter().find(|g| g.letter == letter)
    }
}

/// Façon dont les clubs de la division inférieure montent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Promotion {
    /// Ces places de chaque groupe montent directement.
    DirectPerGroup { positions: Vec<u16> },
    /// Les clubs classés à `position` dans chaque groupe sont comparés entre groupes
    /// (classement comparatif) ; les `count` meilleurs montent directement, sans barrage.
    BestAcrossGroups { position: u16, count: u16 },
    /// Barrages aller-retour à l'intérieur d'un groupe unique : chaque paire (meilleur, moins bon)
    /// est une confrontation ; chaque vainqueur monte.
    PlayoffInGroup { pairs: Vec<(u16, u16)> },
    /// Barrages aller-retour entre les clubs classés à `position` dans chaque groupe, ordonnés par
    /// le classement comparatif ; `pairs` donne les rangs comparatifs (1 = meilleur) qui s'affrontent.
    /// Chaque vainqueur monte.
    PlayoffAcrossGroups {
        position: u16,
        pairs: Vec<(u16, u16)>,
    },
}

impl Promotion {
    /// Nombre de clubs promus par cette règle, pour une division de `groups` groupes.
    pub fn promoted_count(&self, groups: usize) -> u32 {
        match self {
            Promotion::DirectPerGroup { positions } => (positions.len() * groups) as u32,
            Promotion::BestAcrossGroups { count, .. } => *count as u32,
            Promotion::PlayoffInGroup { pairs } => (pairs.len() * groups) as u32,
            Promotion::PlayoffAcrossGroups { pairs, .. } => pairs.len() as u32,
        }
    }
}

/// Liaison entre deux divisions adjacentes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    pub upper: String,
    pub lower: String,
    /// Places reléguées dans chaque groupe de la division supérieure.
    pub relegated_positions: Vec<u16>,
    /// Règles de montée depuis la division inférieure (cumulées).
    pub promotion: Vec<Promotion>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pyramid {
    pub divisions: Vec<Division>,
    pub links: Vec<Link>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PyramidError {
    UnknownDivision(String),
    UnbalancedLink {
        upper: String,
        lower: String,
        down: u32,
        up: u32,
    },
    PositionOutOfGroup {
        division: String,
        position: u16,
    },
    PositionsOverlap {
        division: String,
        position: u16,
    },
    GroupTooLarge {
        division: String,
        group: String,
        size: u16,
    },
}

impl std::fmt::Display for PyramidError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownDivision(d) => write!(f, "division inconnue : {d}"),
            Self::UnbalancedLink {
                upper,
                lower,
                down,
                up,
            } => {
                write!(
                    f,
                    "liaison {upper} ↔ {lower} : {down} descente(s) pour {up} montée(s)"
                )
            }
            Self::PositionOutOfGroup { division, position } => {
                write!(f, "{division} : la place {position} n'existe pas")
            }
            Self::PositionsOverlap { division, position } => {
                write!(
                    f,
                    "{division} : la place {position} serait à la fois promue et reléguée"
                )
            }
            Self::GroupTooLarge {
                division,
                group,
                size,
            } => {
                write!(
                    f,
                    "{division} groupe {group} : {size} clubs, le maximum est 20"
                )
            }
        }
    }
}

impl Pyramid {
    pub fn division(&self, id: &str) -> Option<&Division> {
        self.divisions.iter().find(|d| d.id == id)
    }
    /// Retrouve une division par son libellé, quelle que soit l'écriture
    /// (« National III », « national 3 », « NATIONAL-3 »…).
    pub fn by_name(&self, name: &str) -> Option<&Division> {
        let n = canonical(name);
        self.divisions
            .iter()
            .find(|d| canonical(&d.name) == n || canonical(&d.id) == n)
    }
    pub fn total_clubs(&self) -> u32 {
        self.divisions.iter().map(Division::club_count).sum()
    }
    pub fn total_groups(&self) -> usize {
        self.divisions.iter().map(|d| d.groups.len()).sum()
    }

    /// Vérifie la cohérence structurelle : montées = descentes sur chaque liaison, places valides,
    /// aucune place à la fois promue et reléguée, groupes de 20 clubs au plus.
    pub fn validate(&self) -> Result<(), PyramidError> {
        for d in &self.divisions {
            for g in &d.groups {
                if g.size > 20 {
                    return Err(PyramidError::GroupTooLarge {
                        division: d.id.clone(),
                        group: g.letter.clone(),
                        size: g.size,
                    });
                }
            }
        }
        for l in &self.links {
            let up = self
                .division(&l.upper)
                .ok_or_else(|| PyramidError::UnknownDivision(l.upper.clone()))?;
            let lo = self
                .division(&l.lower)
                .ok_or_else(|| PyramidError::UnknownDivision(l.lower.clone()))?;
            let min_up = up.groups.iter().map(|g| g.size).min().unwrap_or(0);
            let min_lo = lo.groups.iter().map(|g| g.size).min().unwrap_or(0);
            for &p in &l.relegated_positions {
                if p == 0 || p > min_up {
                    return Err(PyramidError::PositionOutOfGroup {
                        division: up.id.clone(),
                        position: p,
                    });
                }
            }
            let down = (l.relegated_positions.len() * up.groups.len()) as u32;
            let upc: u32 = l
                .promotion
                .iter()
                .map(|p| p.promoted_count(lo.groups.len()))
                .sum();
            if down != upc {
                return Err(PyramidError::UnbalancedLink {
                    upper: up.id.clone(),
                    lower: lo.id.clone(),
                    down,
                    up: upc,
                });
            }
            // Les places promues de la division inférieure ne doivent pas être reléguées vers l'échelon d'en dessous.
            let lower_releg: Vec<u16> = self
                .links
                .iter()
                .filter(|x| x.upper == lo.id)
                .flat_map(|x| x.relegated_positions.clone())
                .collect();
            for p in &l.promotion {
                let positions: Vec<u16> = match p {
                    Promotion::DirectPerGroup { positions } => positions.clone(),
                    Promotion::BestAcrossGroups { position, .. }
                    | Promotion::PlayoffAcrossGroups { position, .. } => vec![*position],
                    Promotion::PlayoffInGroup { pairs } => {
                        pairs.iter().flat_map(|(a, b)| [*a, *b]).collect()
                    }
                };
                for pos in positions {
                    if pos == 0 || pos > min_lo {
                        return Err(PyramidError::PositionOutOfGroup {
                            division: lo.id.clone(),
                            position: pos,
                        });
                    }
                    if lower_releg.contains(&pos) {
                        return Err(PyramidError::PositionsOverlap {
                            division: lo.id.clone(),
                            position: pos,
                        });
                    }
                }
            }
        }
        Ok(())
    }
}

/// Normalise un libellé pour les comparaisons : minuscules, sans accents, sans apostrophe ni espace.
pub fn normalize(s: &str) -> String {
    s.chars()
        .flat_map(|c| c.to_lowercase())
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ä' | 'ã' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' | 'í' | 'ì' => 'i',
            'ô' | 'ö' | 'ó' | 'ò' | 'õ' => 'o',
            'ù' | 'û' | 'ü' | 'ú' => 'u',
            'ç' => 'c',
            'ÿ' => 'y',
            'ñ' => 'n',
            'œ' => 'o',
            c => c,
        })
        .filter(|c| c.is_ascii_alphanumeric())
        .collect()
}

/// Forme de comparaison : normalisée, avec un suffixe en chiffres romains II ou III ramené à 2 ou 3.
fn canonical(s: &str) -> String {
    let n = normalize(s);
    if let Some(b) = n.strip_suffix("iii") {
        format!("{b}3")
    } else if let Some(b) = n.strip_suffix("ii") {
        format!("{b}2")
    } else {
        n
    }
}

fn groups(n: usize, size: u16) -> Vec<GroupSpec> {
    (0..n)
        .map(|i| GroupSpec {
            letter: ((b'A' + i as u8) as char).to_string(),
            size,
        })
        .collect()
}

fn div(level: u8, id: &str, name: &str, n: usize, size: u16) -> Division {
    Division {
        level,
        id: id.into(),
        name: name.into(),
        groups: groups(n, size),
    }
}

/// Pyramide officielle validée (dossier, section 2) et règles de montée et descente (sections 3 et 4).
pub fn official_pyramid() -> Pyramid {
    use Promotion::*;
    Pyramid {
        divisions: vec![
            div(1, "kings-league", "King's League", 1, 20),
            div(2, "princes-league", "Prince's League", 1, 20),
            div(3, "pro-league", "Pro League", 2, 20),
            div(4, "national", "National", 3, 16),
            div(5, "national-2", "National II", 4, 16),
            div(6, "national-3", "National III", 4, 16),
            div(7, "regional", "Régional", 4, 16),
            div(8, "regional-2", "Régional II", 4, 16),
            div(9, "regional-3", "Régional III", 8, 16),
        ],
        links: vec![
            Link {
                upper: "kings-league".into(),
                lower: "princes-league".into(),
                relegated_positions: vec![18, 19, 20],
                promotion: vec![
                    DirectPerGroup { positions: vec![1] },
                    PlayoffInGroup {
                        pairs: vec![(2, 5), (3, 4)],
                    },
                ],
            },
            Link {
                upper: "princes-league".into(),
                lower: "pro-league".into(),
                relegated_positions: vec![18, 19, 20],
                promotion: vec![
                    DirectPerGroup { positions: vec![1] },
                    PlayoffAcrossGroups {
                        position: 2,
                        pairs: vec![(1, 2)],
                    },
                ],
            },
            Link {
                upper: "pro-league".into(),
                lower: "national".into(),
                relegated_positions: vec![19, 20],
                promotion: vec![
                    DirectPerGroup { positions: vec![1] },
                    BestAcrossGroups {
                        position: 2,
                        count: 1,
                    },
                ],
            },
            Link {
                upper: "national".into(),
                lower: "national-2".into(),
                relegated_positions: vec![15, 16],
                promotion: vec![
                    DirectPerGroup { positions: vec![1] },
                    PlayoffAcrossGroups {
                        position: 2,
                        pairs: vec![(1, 4), (2, 3)],
                    },
                ],
            },
            Link {
                upper: "national-2".into(),
                lower: "national-3".into(),
                relegated_positions: vec![15, 16],
                promotion: vec![DirectPerGroup {
                    positions: vec![1, 2],
                }],
            },
            Link {
                upper: "national-3".into(),
                lower: "regional".into(),
                relegated_positions: vec![15, 16],
                promotion: vec![DirectPerGroup {
                    positions: vec![1, 2],
                }],
            },
            Link {
                upper: "regional".into(),
                lower: "regional-2".into(),
                relegated_positions: vec![15, 16],
                promotion: vec![DirectPerGroup {
                    positions: vec![1, 2],
                }],
            },
            Link {
                upper: "regional-2".into(),
                lower: "regional-3".into(),
                relegated_positions: vec![15, 16],
                promotion: vec![DirectPerGroup { positions: vec![1] }],
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn official_pyramid_matches_the_dossier() {
        let p = official_pyramid();
        assert_eq!(p.total_clubs(), 512);
        // Le tableau détaillé du dossier donne 1+1+2+3+4+4+4+4+8 = 31 groupes, alors que sa ligne
        // de total indique 30. Le détail par division, explicite, fait foi en attendant la réponse
        // de l'utilisateur (signalé le 2026-12-25).
        assert_eq!(p.total_groups(), 31);
        assert_eq!(p.divisions.len(), 9);
        let counts: Vec<u32> = p.divisions.iter().map(Division::club_count).collect();
        assert_eq!(counts, vec![20, 20, 40, 48, 64, 64, 64, 64, 128]);
        let official: u32 = p
            .divisions
            .iter()
            .filter(|d| d.level <= 4)
            .map(Division::club_count)
            .sum();
        assert_eq!(official, 128, "divisions 1 à 4 : 128 clubs officiels");
        p.validate().unwrap();
        // Régional III est le dernier échelon : aucune relégation depuis ce niveau.
        assert!(p.links.iter().all(|l| l.upper != "regional-3"));
    }

    #[test]
    fn every_link_has_as_many_ups_as_downs() {
        let p = official_pyramid();
        let expected = [3, 3, 4, 6, 8, 8, 8, 8];
        for (l, e) in p.links.iter().zip(expected) {
            let up = p.division(&l.upper).unwrap();
            let lo = p.division(&l.lower).unwrap();
            let down = l.relegated_positions.len() as u32 * up.groups.len() as u32;
            let ups: u32 = l
                .promotion
                .iter()
                .map(|x| x.promoted_count(lo.groups.len()))
                .sum();
            assert_eq!((down, ups), (e, e), "{} ↔ {}", l.upper, l.lower);
        }
    }

    #[test]
    fn an_unbalanced_link_is_refused() {
        let mut p = official_pyramid();
        p.links[0].relegated_positions = vec![17, 18, 19, 20];
        assert!(matches!(
            p.validate(),
            Err(PyramidError::UnbalancedLink { down: 4, up: 3, .. })
        ));
    }

    #[test]
    fn names_are_found_whatever_the_spelling() {
        let p = official_pyramid();
        for s in [
            "King's League",
            "kings league",
            "KINGS-LEAGUE",
            "Regional II",
            "Régional II",
            "national 3",
        ] {
            assert!(p.by_name(s).is_some(), "{s}");
        }
        assert_eq!(p.by_name("National III").unwrap().id, "national-3");
        assert!(p.by_name("Ligue 1").is_none());
    }
}
