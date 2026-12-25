//! Tests de la V0.3 : import, validation, conflits, monde officiel.

use fws_import::{analyse, propose, read_file, Entity};
use fws_rules::official_pyramid;
use fws_store::saves::{Saves, SnapshotKind};
use fws_store::*;
use rust_xlsxwriter::Workbook;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use tempfile::tempdir;

const TEMPLATE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../data/official/Modele_Donnees_Mireva.xlsx"
);

fn analyse_file(path: &Path, known: &BTreeSet<String>) -> fws_import::Analysis {
    let src = read_file(path).unwrap();
    let maps: Vec<_> = src.sheets.iter().map(propose).collect();
    analyse(&src, &maps, &official_pyramid(), known)
}

/// Classeur de test au format du modèle de l'utilisateur, avec des noms fictifs « Club test N ».
fn write_clubs(
    dir: &Path,
    name: &str,
    count_per_group: Option<usize>,
    named: bool,
    extra_players: bool,
) -> PathBuf {
    let p = dir.join(name);
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet().set_name("Clubs").unwrap();
    for (c, h) in [
        "club_id",
        "nom_club",
        "division",
        "groupe",
        "ville",
        "capacite_stade",
    ]
    .iter()
    .enumerate()
    {
        ws.write_string(0, c as u16, *h).unwrap();
    }
    let mut row = 1u32;
    for d in official_pyramid().divisions.iter().filter(|d| d.level <= 4) {
        for g in &d.groups {
            for _ in 0..count_per_group.unwrap_or(g.size as usize) {
                ws.write_string(row, 0, format!("MIR-CLUB-{row:03}"))
                    .unwrap();
                if named {
                    ws.write_string(row, 1, format!("Club test {row}")).unwrap();
                }
                ws.write_string(row, 2, &d.name).unwrap();
                ws.write_string(row, 3, &g.letter).unwrap();
                ws.write_number(row, 5, 10_000.0 + row as f64).unwrap();
                row += 1;
            }
        }
    }
    if extra_players {
        let pl = wb.add_worksheet().set_name("Joueurs").unwrap();
        for (c, h) in [
            "player_id",
            "nom_complet",
            "date_naissance (AAAA-MM-JJ)",
            "pied_fort",
            "club_id",
            "GEN",
        ]
        .iter()
        .enumerate()
        {
            pl.write_string(0, c as u16, *h).unwrap();
        }
        pl.write_string(1, 0, "P-001").unwrap();
        pl.write_string(1, 1, "Alexandre Genestet").unwrap();
        pl.write_string(1, 2, "2009-03-14").unwrap();
        pl.write_string(1, 3, "gauche").unwrap();
        pl.write_string(1, 4, "MIR-CLUB-001").unwrap();
        pl.write_string(1, 5, "74").unwrap();
    }
    wb.save(&p).unwrap();
    p
}

fn dev_world(dir: &Path) -> Store {
    let mut s = Store::open(dir.join("dev.fws")).unwrap();
    s.create_world("w-dev", "Développement", 1, fws_core::Provenance::Synthetic)
        .unwrap();
    s
}

fn opts(overwrite: bool) -> ImportOptions {
    ImportOptions {
        role: "efl_manager".into(),
        overwrite,
    }
}

#[test]
fn the_users_template_is_read_as_is_and_blocks_the_official_world() {
    let src = read_file(Path::new(TEMPLATE)).unwrap();
    let maps: Vec<_> = src.sheets.iter().map(propose).collect();
    let kinds: Vec<_> = src
        .sheets
        .iter()
        .zip(&maps)
        .map(|(s, m)| (s.name.as_str(), m.as_ref().map(|m| m.entity)))
        .collect();
    assert_eq!(
        kinds,
        vec![
            ("Clubs", Some(Entity::Club)),
            ("Joueurs", Some(Entity::Player)),
            ("Stades", Some(Entity::Stadium)),
            ("Personnel", Some(Entity::Staff)),
            ("Lisez-moi", None)
        ]
    );
    for (s, m) in src.sheets.iter().zip(&maps).take(4) {
        let m = m.as_ref().unwrap();
        assert!(
            m.columns.iter().all(Option::is_some),
            "feuille {} : colonne non reconnue {:?}",
            s.name,
            s.headers
        );
    }
    let a = analyse(&src, &maps, &official_pyramid(), &BTreeSet::new());
    assert_eq!(a.report.errors(), 0, "{:#?}", a.report.issues);
    assert_eq!(a.clubs.len(), 128);
    assert!(
        a.clubs.iter().all(|c| c.name.is_none()),
        "aucun nom inventé"
    );
    assert_eq!(
        a.report.warnings(),
        128,
        "un avertissement par club sans nom"
    );
    let problems = official_readiness_from(&a.clubs, &official_pyramid());
    assert_eq!(problems.len(), 7, "{problems:#?}");
    assert!(problems
        .iter()
        .any(|p| p == "Pro League groupe B : 20 club(s) sans nom"));
    let d = tempdir().unwrap();
    let r = Store::create_official_world(
        &d.path().join("officiel.fws"),
        "Miréva",
        2027,
        &a,
        Path::new(TEMPLATE),
        &official_pyramid(),
    );
    assert!(matches!(r, Err(StoreError::Invalid(m)) if m.contains("données manquantes")));
    assert!(
        !d.path().join("officiel.fws").exists(),
        "aucun fichier créé"
    );
}

#[test]
fn a_complete_file_creates_the_official_world_with_every_safeguard() {
    let d = tempdir().unwrap();
    let src = write_clubs(d.path(), "clubs.xlsx", None, true, true);
    let a = analyse_file(&src, &BTreeSet::new());
    assert!(a.report.importable(), "{:#?}", a.report.issues);
    let path = d.path().join("officiel.fws");
    let s =
        Store::create_official_world(&path, "Miréva", 2027, &a, &src, &official_pyramid()).unwrap();
    let w = s.world().unwrap();
    assert_eq!(
        (w.provenance.as_str(), w.schema_version),
        ("official", LATEST_SCHEMA)
    );
    let fill = s.group_fill().unwrap();
    assert_eq!(fill.len(), 31);
    for g in fill.iter().filter(|g| g.level <= 4) {
        assert_eq!(
            (g.clubs, g.unnamed),
            (g.size, 0),
            "{} {}",
            g.division_id,
            g.group
        );
    }
    assert!(
        fill.iter().filter(|g| g.level > 4).all(|g| g.clubs == 0),
        "divisions 5 à 9 : générées en V0.4, pas inventées ici"
    );
    let prov: String = s
        .conn()
        .query_row("SELECT provenance FROM club LIMIT 1", [], |r| r.get(0))
        .unwrap();
    assert_eq!(prov, "official");
    let (cap, gen): (i64, String) = s.conn().query_row("SELECT c.stadium_capacity, p.gen_raw FROM club c JOIN player p ON p.club_uid = c.uid WHERE c.uid = 'MIR-CLUB-001'", [], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
    assert_eq!((cap, gen.as_str()), (10_001, "74"));
    // Point de restauration avant import et copie du fichier source.
    let saves = Saves::for_world(&path);
    assert!(saves
        .list(SnapshotKind::Restore)
        .unwrap()
        .iter()
        .any(|m| m.label.contains("Avant import")));
    let imports: Vec<_> = std::fs::read_dir(saves.root().join("imports"))
        .unwrap()
        .collect();
    assert_eq!(imports.len(), 1);
    assert_eq!(s.import_batches().unwrap().len(), 1);
}

#[test]
fn incomplete_groups_block_the_official_world() {
    let d = tempdir().unwrap();
    let src = write_clubs(d.path(), "clubs.xlsx", Some(10), true, false);
    let a = analyse_file(&src, &BTreeSet::new());
    let problems = official_readiness_from(&a.clubs, &official_pyramid());
    assert!(
        problems.contains(&"King's League groupe A : 10 club(s) sur 20".to_string()),
        "{problems:#?}"
    );
}

#[test]
fn existing_values_are_never_overwritten_silently() {
    let d = tempdir().unwrap();
    let mut s = dev_world(d.path());
    let first = write_clubs(d.path(), "v1.xlsx", Some(1), true, false);
    s.import_with_safety(
        &analyse_file(&first, &BTreeSet::new()),
        &first,
        &opts(false),
    )
    .unwrap();

    // Même fichier mais noms différents et villes absentes.
    let second = d.path().join("v2.csv");
    std::fs::write(
        &second,
        "club_id;nom_club;division;groupe;ville\nMIR-CLUB-001;Impérial;King's League;A;\n",
    )
    .unwrap();
    let a = analyse_file(&second, &s.club_ids().unwrap());
    let out = s.import_with_safety(&a, &second, &opts(false)).unwrap();
    assert_eq!(out.conflicts.len(), 1);
    assert_eq!(
        (
            out.conflicts[0].existing.as_str(),
            out.conflicts[0].incoming.as_str(),
            out.conflicts[0].overwritten
        ),
        ("Club test 1", "Impérial", false)
    );
    let name: String = s
        .conn()
        .query_row(
            "SELECT name FROM club WHERE uid = 'MIR-CLUB-001'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(
        name, "Club test 1",
        "valeur existante conservée sans l'option de remplacement"
    );

    let out = s.import_with_safety(&a, &second, &opts(true)).unwrap();
    assert!(out.conflicts[0].overwritten);
    let name: String = s
        .conn()
        .query_row(
            "SELECT name FROM club WHERE uid = 'MIR-CLUB-001'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(name, "Impérial");
    let log = s.edit_log().unwrap();
    let e = log
        .iter()
        .rev()
        .find(|e| e.entity == "club" && e.field == "name")
        .unwrap();
    assert_eq!(
        (
            e.old_value.as_deref(),
            e.new_value.as_deref(),
            e.role.as_str()
        ),
        (Some("Club test 1"), Some("Impérial"), "efl_manager")
    );
    // Une ville vide dans le fichier n'efface rien ; une capacité déjà connue reste en place.
    let cap: i64 = s
        .conn()
        .query_row(
            "SELECT stadium_capacity FROM club WHERE uid = 'MIR-CLUB-001'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(cap, 10_001);
}

#[test]
fn an_import_with_errors_is_refused_and_writes_nothing() {
    let d = tempdir().unwrap();
    let mut s = dev_world(d.path());
    let f = d.path().join("faux.csv");
    std::fs::write(
        &f,
        "club_id;nom_club;division;groupe\nC1;Impérial;Ligue 1;A\n",
    )
    .unwrap();
    let a = analyse_file(&f, &BTreeSet::new());
    assert!(!a.report.importable());
    assert!(s.import_with_safety(&a, &f, &opts(false)).is_err());
    assert!(s.club_ids().unwrap().is_empty());
    assert!(
        Saves::for_world(s.path())
            .list(SnapshotKind::Restore)
            .unwrap()
            .is_empty(),
        "pas de point de restauration inutile"
    );
}

#[test]
fn players_can_refer_to_clubs_already_in_the_world() {
    let d = tempdir().unwrap();
    let mut s = dev_world(d.path());
    let clubs = write_clubs(d.path(), "clubs.xlsx", Some(1), true, false);
    s.import_with_safety(
        &analyse_file(&clubs, &BTreeSet::new()),
        &clubs,
        &opts(false),
    )
    .unwrap();
    let players = d.path().join("joueurs.csv");
    std::fs::write(&players, "player_id;nom_complet;club_id\nP1;Dmitri Genestet;MIR-CLUB-001\nP2;Laurent Genestet;MIR-CLUB-404\n").unwrap();
    let a = analyse_file(&players, &s.club_ids().unwrap());
    assert_eq!(
        a.report.errors(),
        1,
        "seul le club inexistant est une erreur : {:#?}",
        a.report.issues
    );
}

#[test]
fn the_database_itself_refuses_a_21st_club_in_a_group() {
    let d = tempdir().unwrap();
    let s = dev_world(d.path());
    for i in 0..20 {
        s.conn().execute("INSERT INTO club (uid, division_id, group_letter, provenance) VALUES (?1, 'kings-league', 'A', 'synthetic')", [format!("c{i}")]).unwrap();
    }
    let r = s.conn().execute("INSERT INTO club (uid, division_id, group_letter, provenance) VALUES ('c21', 'kings-league', 'A', 'synthetic')", []);
    assert!(r.unwrap_err().to_string().contains("groupe complet"));
}
