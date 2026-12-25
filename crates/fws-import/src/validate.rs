//! Analyse des lignes et rapport : erreurs (bloquent l'import), avertissements (n'empêchent pas
//! l'import mais doivent être lus), doublons potentiels, champs manquants.

use crate::fields::Entity;
use crate::mapping::ColumnMapping;
use crate::read::{Sheet, SourceFile};
use fws_core::CivilDate;
use fws_rules::pyramid::{normalize, Pyramid};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Issue {
    pub severity: Severity,
    pub sheet: String,
    /// Numéro de ligne dans le fichier ; `None` pour un problème qui concerne toute la feuille.
    pub row: Option<usize>,
    pub field: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClubRecord {
    pub club_id: String,
    pub name: Option<String>,
    /// Identifiant de division de la pyramide (`kings-league`…), reconnu à partir du libellé.
    pub division_id: Option<String>,
    pub group: Option<String>,
    pub city: Option<String>,
    pub stadium_name: Option<String>,
    pub stadium_capacity: Option<u32>,
    pub honours: Option<String>,
    pub colors: Option<String>,
    pub nickname: Option<String>,
    pub logo_file: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerRecord {
    pub player_id: String,
    pub full_name: String,
    pub birth_date: Option<String>,
    pub nationality: Option<String>,
    pub main_position: Option<String>,
    pub second_position: Option<String>,
    /// `left`, `right` ou `both`.
    pub strong_foot: Option<String>,
    pub club_id: Option<String>,
    /// Conservés tels qu'écrits : leur échelle et leur sens seront fixés en V0.7 (D-09, D-10).
    pub gen_raw: Option<String>,
    pub potential_raw: Option<String>,
    pub attributes_raw: Option<String>,
    pub portrait_file: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StadiumRecord {
    pub stadium_id: String,
    pub name: String,
    pub city: Option<String>,
    pub capacity: Option<u32>,
    pub club_id: Option<String>,
    pub year_built: Option<i32>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StaffRecord {
    pub staff_id: String,
    pub full_name: String,
    pub role: Option<String>,
    pub birth_date: Option<String>,
    pub nationality: Option<String>,
    pub club_id: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SheetSummary {
    pub sheet: String,
    pub entity: Option<Entity>,
    pub rows: usize,
    pub ignored_columns: Vec<String>,
    /// Nombre de lignes où chaque champ reconnu est vide.
    pub empty_counts: BTreeMap<String, usize>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    pub file_name: String,
    pub sha256: String,
    pub sheets: Vec<SheetSummary>,
    pub issues: Vec<Issue>,
}

impl Report {
    pub fn errors(&self) -> usize {
        self.issues
            .iter()
            .filter(|i| i.severity == Severity::Error)
            .count()
    }
    pub fn warnings(&self) -> usize {
        self.issues
            .iter()
            .filter(|i| i.severity == Severity::Warning)
            .count()
    }
    pub fn importable(&self) -> bool {
        self.errors() == 0
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Analysis {
    pub report: Report,
    pub clubs: Vec<ClubRecord>,
    pub players: Vec<PlayerRecord>,
    pub stadiums: Vec<StadiumRecord>,
    pub staff: Vec<StaffRecord>,
}

/// Lecture d'une date : AAAA-MM-JJ, JJ/MM/AAAA, JJ-MM-AAAA ou JJ.MM.AAAA. Rend la forme ISO.
pub fn parse_date(s: &str) -> Option<String> {
    let parts: Vec<&str> = s.trim().split(['-', '/', '.']).collect();
    if parts.len() != 3 {
        return None;
    }
    let n: Vec<i64> = parts
        .iter()
        .map(|p| p.trim().parse::<i64>())
        .collect::<Result<_, _>>()
        .ok()?;
    let (y, m, d) = if parts[0].len() == 4 {
        (n[0], n[1], n[2])
    } else if parts[2].len() == 4 {
        (n[2], n[1], n[0])
    } else {
        return None;
    };
    let c = CivilDate::new(y as i32, u8::try_from(m).ok()?, u8::try_from(d).ok()?)?;
    Some(c.to_string())
}

fn parse_uint(s: &str) -> Option<u32> {
    let digits: String = s
        .chars()
        .filter(|c| {
            !c.is_whitespace() && *c != '\u{202f}' && *c != '\u{a0}' && *c != '.' && *c != '\''
        })
        .collect();
    digits.parse().ok()
}

fn parse_foot(s: &str) -> Option<&'static str> {
    match normalize(s).as_str() {
        "droit" | "d" | "right" | "r" | "droitier" => Some("right"),
        "gauche" | "g" | "left" | "l" | "gaucher" => Some("left"),
        "deux" | "lesdeux" | "ambidextre" | "both" | "2" => Some("both"),
        _ => None,
    }
}

struct Ctx<'a> {
    issues: &'a mut Vec<Issue>,
    sheet: &'a str,
}

impl Ctx<'_> {
    fn push(
        &mut self,
        severity: Severity,
        row: Option<usize>,
        field: Option<&str>,
        message: String,
    ) {
        self.issues.push(Issue {
            severity,
            sheet: self.sheet.to_string(),
            row,
            field: field.map(String::from),
            message,
        });
    }
}

/// Analyse un fichier lu, avec la correspondance validée par l'utilisateur pour chaque feuille
/// (`None` = feuille ignorée). `known_club_ids` : clubs déjà présents dans le monde.
pub fn analyse(
    source: &SourceFile,
    mappings: &[Option<ColumnMapping>],
    pyramid: &Pyramid,
    known_club_ids: &BTreeSet<String>,
) -> Analysis {
    let mut a = Analysis {
        report: Report {
            file_name: source.file_name.clone(),
            sha256: source.sha256.clone(),
            ..Default::default()
        },
        ..Default::default()
    };
    let mut issues = vec![];
    // Les clubs d'abord, pour que les joueurs, stades et personnels puissent s'y référer.
    let mut order: Vec<usize> = (0..source.sheets.len()).collect();
    order.sort_by_key(|&i| {
        mappings
            .get(i)
            .cloned()
            .flatten()
            .map(|m| m.entity != Entity::Club)
    });
    let mut summaries: BTreeMap<usize, SheetSummary> = BTreeMap::new();
    for i in order {
        let sheet = &source.sheets[i];
        let mapping = mappings.get(i).cloned().flatten();
        let mut summary = SheetSummary {
            sheet: sheet.name.clone(),
            entity: mapping.as_ref().map(|m| m.entity),
            rows: sheet.rows.len(),
            ..Default::default()
        };
        if let Some(m) = &mapping {
            let mut ctx = Ctx {
                issues: &mut issues,
                sheet: &sheet.name,
            };
            analyse_sheet(
                sheet,
                m,
                pyramid,
                known_club_ids,
                &mut a,
                &mut ctx,
                &mut summary,
            );
        }
        summaries.insert(i, summary);
    }
    a.report.sheets = summaries.into_values().collect();
    issues.sort_by(|x, y| (x.severity, &x.sheet, x.row).cmp(&(y.severity, &y.sheet, y.row)));
    a.report.issues = issues;
    a
}

fn analyse_sheet(
    sheet: &Sheet,
    m: &ColumnMapping,
    pyramid: &Pyramid,
    known: &BTreeSet<String>,
    a: &mut Analysis,
    ctx: &mut Ctx,
    summary: &mut SheetSummary,
) {
    let col_of: BTreeMap<&str, usize> = m
        .columns
        .iter()
        .enumerate()
        .filter_map(|(i, c)| c.as_deref().map(|k| (k, i)))
        .collect();
    summary.ignored_columns = m
        .columns
        .iter()
        .zip(&sheet.headers)
        .filter(|(c, h)| c.is_none() && !h.is_empty())
        .map(|(_, h)| h.clone())
        .collect();
    for f in m.entity.fields() {
        if f.required && !col_of.contains_key(f.key) {
            ctx.push(
                Severity::Error,
                None,
                Some(f.key),
                format!("colonne obligatoire « {} » introuvable", f.label),
            );
            return;
        }
    }
    for f in m.entity.fields() {
        if let Some(&c) = col_of.get(f.key) {
            let n = sheet
                .rows
                .iter()
                .filter(|(_, r)| r.get(c).is_none_or(|v| v.is_empty()))
                .count();
            summary.empty_counts.insert(f.key.to_string(), n);
        }
    }
    let mut seen_ids: BTreeMap<String, usize> = BTreeMap::new();
    let club_ids: BTreeSet<String> = known
        .iter()
        .cloned()
        .chain(a.clubs.iter().map(|c| c.club_id.clone()))
        .collect();

    for (row_no, cells) in &sheet.rows {
        let row = Some(*row_no);
        let get = |k: &str| {
            col_of
                .get(k)
                .and_then(|&c| cells.get(c))
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        };
        let id_key = m.entity.fields()[0].key;
        let Some(id) = get(id_key) else {
            ctx.push(
                Severity::Error,
                row,
                Some(id_key),
                "identifiant manquant".into(),
            );
            continue;
        };
        if let Some(prev) = seen_ids.insert(id.clone(), *row_no) {
            ctx.push(
                Severity::Error,
                row,
                Some(id_key),
                format!("identifiant « {id} » déjà utilisé ligne {prev}"),
            );
            continue;
        }
        let date = |ctx: &mut Ctx, k: &str| -> Option<String> {
            let v = get(k)?;
            match parse_date(&v) {
                Some(d) => Some(d),
                None => {
                    ctx.push(
                        Severity::Error,
                        row,
                        Some(k),
                        format!("date « {v} » illisible (attendu AAAA-MM-JJ ou JJ/MM/AAAA)"),
                    );
                    None
                }
            }
        };
        let club_ref = |ctx: &mut Ctx| -> Option<String> {
            let v = get("club_id")?;
            if !club_ids.contains(&v) {
                ctx.push(
                    Severity::Error,
                    row,
                    Some("club_id"),
                    format!("club « {v} » inconnu : absent du fichier et du monde"),
                );
            }
            Some(v)
        };
        let uint = |ctx: &mut Ctx, k: &str| -> Option<u32> {
            let v = get(k)?;
            match parse_uint(&v) {
                Some(n) => Some(n),
                None => {
                    ctx.push(
                        Severity::Error,
                        row,
                        Some(k),
                        format!("nombre entier attendu, « {v} » reçu"),
                    );
                    None
                }
            }
        };
        match m.entity {
            Entity::Club => {
                let mut r = ClubRecord {
                    club_id: id.clone(),
                    ..Default::default()
                };
                r.name = get("name");
                if r.name.is_none() {
                    ctx.push(Severity::Warning, row, Some("name"), format!("{id} : nom du club manquant ; le monde officiel ne pourra pas être créé sans lui"));
                }
                if let Some(dv) = get("division") {
                    match pyramid.by_name(&dv) {
                        Some(d) => {
                            r.division_id = Some(d.id.clone());
                            if d.level > 4 {
                                ctx.push(Severity::Warning, row, Some("division"), format!("{id} : {} (niveau {}) ; les divisions 5 à 9 sont normalement générées par le jeu (D-28)", d.name, d.level));
                            }
                            match get("group") {
                                Some(g) => {
                                    let g = g.to_uppercase();
                                    if d.group(&g).is_some() {
                                        r.group = Some(g)
                                    } else {
                                        ctx.push(
                                            Severity::Error,
                                            row,
                                            Some("group"),
                                            format!(
                                                "{id} : la division {} n'a pas de groupe « {g} »",
                                                d.name
                                            ),
                                        );
                                    }
                                }
                                None if d.groups.len() == 1 => {
                                    r.group = Some(d.groups[0].letter.clone())
                                }
                                None => ctx.push(
                                    Severity::Error,
                                    row,
                                    Some("group"),
                                    format!(
                                        "{id} : groupe manquant ({} a {} groupes)",
                                        d.name,
                                        d.groups.len()
                                    ),
                                ),
                            }
                        }
                        None => ctx.push(
                            Severity::Error,
                            row,
                            Some("division"),
                            format!("{id} : division « {dv} » inconnue de la pyramide"),
                        ),
                    }
                } else {
                    ctx.push(
                        Severity::Error,
                        row,
                        Some("division"),
                        format!("{id} : division manquante"),
                    );
                }
                r.city = get("city");
                r.stadium_name = get("stadium_name");
                r.stadium_capacity = uint(ctx, "stadium_capacity");
                r.honours = get("honours");
                r.colors = get("colors");
                r.nickname = get("nickname");
                r.logo_file = get("logo_file");
                r.notes = get("notes");
                a.clubs.push(r);
            }
            Entity::Player => {
                let Some(full_name) = get("full_name") else {
                    ctx.push(
                        Severity::Error,
                        row,
                        Some("full_name"),
                        format!("{id} : nom manquant"),
                    );
                    continue;
                };
                let foot = get("strong_foot");
                let strong_foot = foot.as_deref().and_then(|v| {
                    let f = parse_foot(v);
                    if f.is_none() {
                        ctx.push(
                            Severity::Error,
                            row,
                            Some("strong_foot"),
                            format!(
                                "{id} : pied fort « {v} » non reconnu (droit, gauche, les deux)"
                            ),
                        );
                    }
                    f.map(String::from)
                });
                a.players.push(PlayerRecord {
                    player_id: id.clone(),
                    full_name,
                    birth_date: date(ctx, "birth_date"),
                    nationality: get("nationality"),
                    main_position: get("main_position"),
                    second_position: get("second_position"),
                    strong_foot,
                    club_id: club_ref(ctx),
                    gen_raw: get("gen_raw"),
                    potential_raw: get("potential_raw"),
                    attributes_raw: six_attributes(&get),
                    portrait_file: get("portrait_file"),
                    notes: get("notes"),
                });
            }
            Entity::Stadium => {
                let Some(name) = get("name") else {
                    ctx.push(
                        Severity::Error,
                        row,
                        Some("name"),
                        format!("{id} : nom du stade manquant"),
                    );
                    continue;
                };
                let year_built = get("year_built").and_then(|v| match v.parse::<i32>() {
                    Ok(y) if (1800..=2100).contains(&y) => Some(y),
                    _ => {
                        ctx.push(
                            Severity::Error,
                            row,
                            Some("year_built"),
                            format!("{id} : année « {v} » invalide"),
                        );
                        None
                    }
                });
                a.stadiums.push(StadiumRecord {
                    stadium_id: id.clone(),
                    name,
                    city: get("city"),
                    capacity: uint(ctx, "capacity"),
                    club_id: club_ref(ctx),
                    year_built,
                    notes: get("notes"),
                });
            }
            Entity::Staff => {
                let Some(full_name) = get("full_name") else {
                    ctx.push(
                        Severity::Error,
                        row,
                        Some("full_name"),
                        format!("{id} : nom manquant"),
                    );
                    continue;
                };
                a.staff.push(StaffRecord {
                    staff_id: id.clone(),
                    full_name,
                    role: get("role"),
                    birth_date: date(ctx, "birth_date"),
                    nationality: get("nationality"),
                    club_id: club_ref(ctx),
                    notes: get("notes"),
                });
            }
        }
    }

    // Contrôles sur l'ensemble de la feuille.
    match m.entity {
        Entity::Club => {
            let mut per_group: BTreeMap<(String, String), usize> = BTreeMap::new();
            for c in &a.clubs {
                if let (Some(d), Some(g)) = (&c.division_id, &c.group) {
                    *per_group.entry((d.clone(), g.clone())).or_default() += 1;
                }
            }
            for ((d, g), n) in per_group {
                let div = pyramid.division(&d).expect("division reconnue");
                let size = div.group(&g).expect("groupe reconnu").size as usize;
                if n > size {
                    ctx.push(
                        Severity::Error,
                        None,
                        Some("group"),
                        format!("{} groupe {g} : {n} clubs pour {size} places", div.name),
                    );
                }
            }
            potential_duplicates(
                ctx,
                a.clubs.iter().filter_map(|c| {
                    c.name
                        .as_ref()
                        .map(|n| (c.club_id.clone(), normalize(n), n.clone()))
                }),
            );
        }
        Entity::Player => {
            potential_duplicates(
                ctx,
                a.players.iter().map(|p| {
                    (
                        p.player_id.clone(),
                        format!(
                            "{}|{}",
                            normalize(&p.full_name),
                            p.birth_date.clone().unwrap_or_default()
                        ),
                        p.full_name.clone(),
                    )
                }),
            );
        }
        _ => {}
    }
}

/// Les 6 attributs fournis en colonnes séparées sont conservés ensemble, tels quels, « nom=valeur » ;
/// à défaut, la colonne d'attributs en texte libre.
fn six_attributes(get: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    let keys = [
        "attr_speed",
        "attr_shooting",
        "attr_passing",
        "attr_dribbling",
        "attr_defending",
        "attr_physical",
    ];
    let vals: Vec<Option<String>> = keys.iter().map(|k| get(k)).collect();
    if vals.iter().any(Option::is_some) {
        Some(
            keys.iter()
                .zip(vals)
                .map(|(k, v)| format!("{}={}", &k[5..], v.unwrap_or_default()))
                .collect::<Vec<_>>()
                .join(";"),
        )
    } else {
        get("attributes_raw")
    }
}

/// Signale (sans bloquer) des enregistrements différents qui portent la même clé normalisée.
fn potential_duplicates(ctx: &mut Ctx, items: impl Iterator<Item = (String, String, String)>) {
    let mut by_key: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for (id, key, label) in items {
        by_key.entry(key).or_default().push((id, label));
    }
    for v in by_key.values().filter(|v| v.len() > 1) {
        let ids: Vec<_> = v.iter().map(|(i, _)| i.as_str()).collect();
        ctx.push(
            Severity::Warning,
            None,
            None,
            format!("doublon potentiel « {} » : {}", v[0].1, ids.join(", ")),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mapping::propose;
    use fws_rules::official_pyramid;

    type TestSheet<'a> = (&'a str, Vec<&'a str>, Vec<Vec<&'a str>>);

    fn src(sheets: Vec<TestSheet>) -> SourceFile {
        SourceFile {
            file_name: "test.xlsx".into(),
            sha256: "0".repeat(64),
            bytes: 0,
            sheets: sheets
                .into_iter()
                .map(|(n, h, rows)| Sheet {
                    name: n.into(),
                    header_row: 1,
                    headers: h.into_iter().map(String::from).collect(),
                    rows: rows
                        .into_iter()
                        .enumerate()
                        .map(|(i, r)| (i + 2, r.into_iter().map(String::from).collect()))
                        .collect(),
                })
                .collect(),
        }
    }

    fn run(s: &SourceFile) -> Analysis {
        let maps: Vec<_> = s.sheets.iter().map(propose).collect();
        analyse(s, &maps, &official_pyramid(), &BTreeSet::new())
    }

    const CLUB_H: [&str; 4] = ["club_id", "nom_club", "division", "groupe"];

    #[test]
    fn a_clean_file_is_importable_and_nothing_is_invented() {
        let s = src(vec![
            (
                "Clubs",
                CLUB_H.to_vec(),
                vec![
                    vec!["C1", "Impérial", "King's League", "A"],
                    vec!["C2", "", "Pro League", "B"],
                ],
            ),
            (
                "Joueurs",
                vec![
                    "player_id",
                    "nom_complet",
                    "date_naissance",
                    "pied_fort",
                    "club_id",
                    "GEN",
                ],
                vec![vec![
                    "P1",
                    "Alexandre Genestet",
                    "14/03/2009",
                    "Gauche",
                    "C1",
                    "74",
                ]],
            ),
        ]);
        let a = run(&s);
        assert!(a.report.importable(), "{:?}", a.report.issues);
        assert_eq!(a.clubs[0].division_id.as_deref(), Some("kings-league"));
        assert_eq!(a.clubs[1].name, None, "un nom vide reste vide");
        assert_eq!(a.clubs[1].city, None);
        let p = &a.players[0];
        assert_eq!(
            (
                p.birth_date.as_deref(),
                p.strong_foot.as_deref(),
                p.gen_raw.as_deref()
            ),
            (Some("2009-03-14"), Some("left"), Some("74"))
        );
        assert_eq!(a.report.warnings(), 1, "nom de C2 manquant signalé");
    }

    #[test]
    fn every_problem_is_reported_with_its_row() {
        let s = src(vec![
            (
                "Clubs",
                CLUB_H.to_vec(),
                vec![
                    vec!["C1", "Impérial", "King's League", "A"],
                    vec!["C1", "Doublon", "King's League", "A"],
                    vec!["C3", "Origin", "Ligue 1", "A"],
                    vec!["C4", "Valiant", "Pro League", "Z"],
                    vec!["C5", "Paradise", "National", ""],
                    vec!["", "Sans id", "National", "A"],
                    vec!["C7", "impérial", "Prince's League", "A"],
                ],
            ),
            (
                "Joueurs",
                vec![
                    "player_id",
                    "nom_complet",
                    "date_naissance",
                    "pied_fort",
                    "club_id",
                ],
                vec![
                    vec!["P1", "Dmitri Genestet", "31/02/2010", "droit", "C1"],
                    vec!["P2", "Laurent Genestet", "2011-05-01", "côté", "C1"],
                    vec!["P3", "Inconnu", "", "", "C999"],
                    vec!["P4", "", "", "", "C1"],
                ],
            ),
        ]);
        let a = run(&s);
        let msgs: Vec<String> = a
            .report
            .issues
            .iter()
            .map(|i| format!("{:?} {}:{:?} {}", i.severity, i.sheet, i.row, i.message))
            .collect();
        let has = |frag: &str| {
            assert!(
                msgs.iter().any(|m| m.contains(frag)),
                "absent : {frag}\n{msgs:#?}"
            )
        };
        has("déjà utilisé ligne 2");
        has("« Ligue 1 » inconnue");
        has("pas de groupe « Z »");
        has("groupe manquant (National a 3 groupes)");
        has("identifiant manquant");
        has("doublon potentiel « Impérial » : C1, C7");
        has("date « 31/02/2010 » illisible");
        has("pied fort « côté » non reconnu");
        has("club « C999 » inconnu");
        has("P4 : nom manquant");
        assert!(!a.report.importable());
        assert_eq!(
            a.report
                .issues
                .iter()
                .find(|i| i.message.contains("Ligue 1"))
                .unwrap()
                .row,
            Some(4)
        );
    }

    #[test]
    fn too_many_clubs_in_a_group_is_an_error() {
        let rows: Vec<Vec<String>> = (0..21)
            .map(|i| {
                vec![
                    format!("C{i}"),
                    format!("Club {i}"),
                    "King's League".into(),
                    "A".into(),
                ]
            })
            .collect();
        let rows_ref: Vec<Vec<&str>> = rows
            .iter()
            .map(|r| r.iter().map(String::as_str).collect())
            .collect();
        let a = run(&src(vec![("Clubs", CLUB_H.to_vec(), rows_ref)]));
        assert!(a
            .report
            .issues
            .iter()
            .any(|i| i.message.contains("21 clubs pour 20 places")));
    }

    #[test]
    fn missing_required_column_blocks_the_sheet() {
        let s = src(vec![(
            "Joueurs",
            vec!["player_id", "club_id"],
            vec![vec!["P1", "C1"]],
        )]);
        let maps = vec![Some(ColumnMapping {
            entity: Entity::Player,
            columns: vec![Some("player_id".into()), Some("club_id".into())],
        })];
        let a = analyse(&s, &maps, &official_pyramid(), &BTreeSet::new());
        assert!(a
            .report
            .issues
            .iter()
            .any(|i| i.message.contains("colonne obligatoire « Nom complet »")));
        assert!(a.players.is_empty());
    }

    #[test]
    fn dates_and_numbers_in_french_formats() {
        assert_eq!(parse_date("2009-03-14").as_deref(), Some("2009-03-14"));
        assert_eq!(parse_date("14/03/2009").as_deref(), Some("2009-03-14"));
        assert_eq!(parse_date("14.03.2009").as_deref(), Some("2009-03-14"));
        assert_eq!(parse_date("29/02/2027"), None);
        assert_eq!(parse_date("03/14"), None);
        assert_eq!(parse_uint("12 000"), Some(12000));
        assert_eq!(parse_uint("12\u{202f}000"), Some(12000));
        assert_eq!(parse_uint("douze"), None);
    }
}
