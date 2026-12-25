use fws_core::{Provenance, WorldDay};
use fws_store::*;
use tempfile::tempdir;

fn new_world(dir: &std::path::Path) -> (std::path::PathBuf, Store) {
    let p = dir.join("monde.fws");
    let mut s = Store::open(&p).unwrap();
    s.create_world("world-test-1", "Monde de test", 2027, Provenance::Synthetic)
        .unwrap();
    (p, s)
}

#[test]
fn new_file_is_at_latest_schema_and_holds_the_world() {
    let d = tempdir().unwrap();
    let (_, s) = new_world(d.path());
    assert_eq!(s.schema_version().unwrap(), LATEST_SCHEMA);
    let w = s.world().unwrap();
    assert_eq!(w.current_date, "2027-07-01");
    assert_eq!(w.currency, "EUR");
    assert_eq!(w.provenance, "synthetic");
}

#[test]
fn reopening_preserves_everything() {
    let d = tempdir().unwrap();
    let (p, s) = new_world(d.path());
    let before = s.world().unwrap();
    drop(s);
    assert_eq!(Store::open(&p).unwrap().world().unwrap(), before);
}

#[test]
fn migration_down_that_would_lose_data_is_refused() {
    let d = tempdir().unwrap();
    let (p, s) = new_world(d.path());
    drop(s);
    assert!(matches!(
        fws_store::migrate_file(&p, 0),
        Err(StoreError::Migration { .. })
    ));
    // L'original est intact, toujours au dernier schéma, avec son monde.
    let s = Store::open_raw(&p).unwrap();
    assert_eq!(s.schema_version().unwrap(), LATEST_SCHEMA);
    assert_eq!(s.world().unwrap().name, "Monde de test");
}

#[test]
fn migration_down_then_up_on_an_empty_base() {
    let d = tempdir().unwrap();
    let p = d.path().join("vide.fws");
    drop(Store::open(&p).unwrap());
    fws_store_migrate_to(&p, 0);
    let raw = Store::open_raw(&p).unwrap();
    assert_eq!(raw.schema_version().unwrap(), 0);
    let tables: i64 = raw
        .conn()
        .query_row(
            "SELECT count(*) FROM sqlite_master WHERE type='table'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(tables, 0, "le retour en v0 doit retirer toutes les tables");
    drop(raw);
    fws_store_migrate_to(&p, 1);
    assert_eq!(Store::open_raw(&p).unwrap().schema_version().unwrap(), 1);
}

fn fws_store_migrate_to(p: &std::path::Path, v: u32) {
    fws_store::migrate_file_for_tests(p, v).unwrap();
}

#[test]
fn schema_newer_than_software_is_refused_without_touching_the_file() {
    let d = tempdir().unwrap();
    let (p, s) = new_world(d.path());
    s.conn().pragma_update(None, "user_version", 99).unwrap();
    drop(s);
    let size_before = std::fs::metadata(&p).unwrap().len();
    match Store::open(&p) {
        Err(StoreError::SchemaTooNew { found: 99, .. }) => {}
        Err(e) => panic!("{e}"),
        Ok(_) => panic!("ouverture acceptée"),
    }
    assert_eq!(std::fs::metadata(&p).unwrap().len(), size_before);
}

#[test]
fn crash_during_migration_leaves_the_original_intact() {
    for step in ["after_copy", "after_migrate", "before_swap"] {
        let d = tempdir().unwrap();
        let p = d.path().join("vide.fws");
        drop(Store::open(&p).unwrap());
        // Base vide redescendue en v0, puis remontée en v1 avec une coupure simulée :
        // l'original en v0 doit rester tel quel.
        fws_store::migrate_file_for_tests(&p, 0).unwrap();
        fws_store::set_fail_at_for_tests(Some(step));
        let r = fws_store::migrate_file_for_tests(&p, 1);
        fws_store::set_fail_at_for_tests(None);
        assert!(
            r.is_err(),
            "étape {step} : la coupure aurait dû interrompre la migration"
        );
        assert_eq!(
            Store::open_raw(&p).unwrap().schema_version().unwrap(),
            0,
            "étape {step} : original modifié"
        );
        assert!(
            !migrating_path(&p).exists(),
            "étape {step} : copie de travail laissée"
        );
    }
}

#[test]
fn abandoned_migration_copy_is_discarded_on_open() {
    let d = tempdir().unwrap();
    let (p, s) = new_world(d.path());
    drop(s);
    std::fs::write(migrating_path(&p), b"copie interrompue").unwrap();
    let s = Store::open(&p).unwrap();
    assert!(!migrating_path(&p).exists());
    assert_eq!(s.world().unwrap().name, "Monde de test");
}

#[test]
fn second_writer_fails_cleanly() {
    let d = tempdir().unwrap();
    let (p, s) = new_world(d.path());
    // Le premier écrivain tient une transaction ouverte.
    s.conn()
        .execute_batch("BEGIN IMMEDIATE; UPDATE world SET current_day = current_day;")
        .unwrap();
    let mut other = Store::open_raw(&p).unwrap();
    match other.rename_world("Concurrent", "mfa") {
        Err(StoreError::Busy) => {}
        r => panic!("attendu Busy, obtenu {r:?}"),
    }
    s.conn().execute_batch("COMMIT").unwrap();
    s.check_integrity().unwrap();
    assert_eq!(s.world().unwrap().name, "Monde de test");
}

#[test]
fn rename_is_logged_with_role_old_and_new_value() {
    let d = tempdir().unwrap();
    let (_, mut s) = new_world(d.path());
    s.rename_world("Miréva 2027", "mfa").unwrap();
    let log = s.edit_log().unwrap();
    assert_eq!(log.len(), 2);
    assert_eq!(log[0].field, "created");
    let e = &log[1];
    assert_eq!((e.role.as_str(), e.field.as_str()), ("mfa", "name"));
    assert_eq!(e.old_value.as_deref(), Some("Monde de test"));
    assert_eq!(e.new_value.as_deref(), Some("Miréva 2027"));
    assert!(s.rename_world("x", "pirate").is_err());
}

#[test]
fn events_are_idempotent_and_append_only() {
    let d = tempdir().unwrap();
    let (_, mut s) = new_world(d.path());
    assert!(s
        .append_event("day/0/test", WorldDay(0), "test", "{}")
        .unwrap());
    assert!(!s
        .append_event("day/0/test", WorldDay(0), "test", "{}")
        .unwrap());
    assert_eq!(s.event_count().unwrap(), 1);
    assert!(s.conn().execute("DELETE FROM world_event", []).is_err());
    assert!(s
        .conn()
        .execute("UPDATE world_event SET kind = 'x'", [])
        .is_err());
}

#[test]
fn only_one_world_per_file_and_invalid_names_refused() {
    let d = tempdir().unwrap();
    let (_, mut s) = new_world(d.path());
    assert!(s
        .create_world("autre", "Autre", 1, Provenance::Synthetic)
        .is_err());
    assert!(s.rename_world("   ", "mfa").is_err());
}
