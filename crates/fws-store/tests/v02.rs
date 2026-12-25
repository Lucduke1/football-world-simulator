//! Tests de la V0.2 : contrats d'interface, montée de schéma, sauvegardes.

use fws_core::contracts::*;
use fws_core::{Provenance, WorldDay};
use fws_store::saves::{Saves, SnapshotKind, AUTOSAVES_KEPT, TRASH_DAYS};
use fws_store::*;
use tempfile::tempdir;

fn new_world(dir: &std::path::Path) -> (std::path::PathBuf, Store) {
    let p = dir.join("monde.fws");
    let mut s = Store::open(&p).unwrap();
    s.create_world("world-test-2", "Monde V0.2", 2027, Provenance::Synthetic)
        .unwrap();
    (p, s)
}

fn rules(version: u32, from: i64, to: Option<i64>, role: &str) -> RulesetVersion {
    RulesetVersion {
        ruleset_id: "division/kings-league".into(),
        version,
        effective_from: WorldDay(from),
        effective_to: to.map(WorldDay),
        params_json: format!("{{\"version\":{version}}}"),
        decided_by_role: role.into(),
    }
}

// ---------- Contrats ----------

#[test]
fn events_come_back_in_deterministic_order_whatever_the_insertion_order() {
    let d = tempdir().unwrap();
    let (_, mut s) = new_world(d.path());
    let mk = |day, prio, ent: &str| EventEnvelope {
        key: EventKey::new(WorldDay(day), "test", ent, None),
        day: WorldDay(day),
        priority: Priority(prio),
        kind: "test".into(),
        entity_uid: ent.into(),
        payload_json: "{}".into(),
    };
    for e in [mk(2, 10, "b"), mk(1, 5, "z"), mk(2, 10, "a"), mk(2, 1, "y")] {
        assert!(s.append_envelope(&e).unwrap());
    }
    assert!(
        !s.append_envelope(&mk(2, 10, "a")).unwrap(),
        "doublon accepté"
    );
    let got: Vec<_> = s
        .events_between(WorldDay(0), WorldDay(10))
        .unwrap()
        .into_iter()
        .map(|e| (e.day.0, e.priority.0, e.entity_uid))
        .collect();
    assert_eq!(
        got,
        vec![
            (1, 5, "z".into()),
            (2, 1, "y".into()),
            (2, 10, "a".into()),
            (2, 10, "b".into())
        ]
    );
}

#[test]
fn rulesets_are_versioned_mfa_only_and_immutable() {
    let d = tempdir().unwrap();
    let (_, mut s) = new_world(d.path());
    s.add_ruleset_version(&rules(1, 0, Some(364), "mfa"))
        .unwrap();
    s.add_ruleset_version(&rules(2, 365, None, "mfa")).unwrap();
    assert!(
        s.add_ruleset_version(&rules(3, 400, None, "mfa")).is_err(),
        "chevauchement accepté"
    );
    assert!(
        s.add_ruleset_version(&rules(3, 900, None, "president"))
            .is_err(),
        "règlement hors MFA accepté"
    );
    assert_eq!(
        s.applicable_ruleset("division/kings-league", WorldDay(10))
            .unwrap()
            .unwrap()
            .version,
        1
    );
    assert_eq!(
        s.applicable_ruleset("division/kings-league", WorldDay(5000))
            .unwrap()
            .unwrap()
            .version,
        2
    );
    assert!(
        s.conn()
            .execute("UPDATE ruleset_version SET params_json = '{}'", [])
            .is_err(),
        "version modifiée"
    );
    assert!(s
        .edit_log()
        .unwrap()
        .iter()
        .any(|e| e.entity == "ruleset" && e.role == "mfa"));
}

#[test]
fn calendar_is_ordered_by_day_then_minute() {
    let d = tempdir().unwrap();
    let (_, mut s) = new_world(d.path());
    let e = |uid: &str, day, minute| CalendarEntry {
        uid: uid.into(),
        day: WorldDay(day),
        minute,
        kind: CalendarKind::Match,
        title: uid.into(),
        entity_uids: vec!["imperial".into(), "origin".into()],
    };
    s.add_calendar_entry(&e("c", 3, Some(1260))).unwrap();
    s.add_calendar_entry(&e("a", 3, Some(900))).unwrap();
    s.add_calendar_entry(&e("b", 1, None)).unwrap();
    s.add_calendar_entry(&e("d", 3, None)).unwrap();
    assert!(s.add_calendar_entry(&e("x", 1, Some(2000))).is_err());
    let got: Vec<_> = s
        .calendar_between(WorldDay(0), WorldDay(5))
        .unwrap()
        .into_iter()
        .map(|e| e.uid)
        .collect();
    assert_eq!(got, vec!["b", "a", "c", "d"]);
    assert_eq!(
        s.calendar_between(WorldDay(3), WorldDay(3)).unwrap()[0].entity_uids,
        vec!["imperial", "origin"]
    );
}

#[test]
fn corrections_follow_d33() {
    let d = tempdir().unwrap();
    let (_, mut s) = new_world(d.path());
    let mut c = Correction {
        uid: "corr-1".into(),
        decided_on: WorldDay(400),
        decided_by_role: "mfa".into(),
        entity: "fixture".into(),
        entity_uid: "fx-1".into(),
        field: "home_goals".into(),
        old_value: "2".into(),
        new_value: "3".into(),
        reason: "Erreur de saisie du score".into(),
        recompute: vec!["standing/kings-league/2027".into()],
    };
    s.record_correction(&c).unwrap();
    let back = s.corrections_for("fixture", "fx-1").unwrap();
    assert_eq!(back, vec![c.clone()]);
    c.uid = "corr-2".into();
    c.decided_by_role = "president".into();
    assert!(s.record_correction(&c).is_err());
    assert!(
        s.conn()
            .execute("DELETE FROM history_correction", [])
            .is_err(),
        "correction effacée"
    );
    let log = s.edit_log().unwrap();
    let last = log.last().unwrap();
    assert_eq!(
        (last.old_value.as_deref(), last.new_value.as_deref()),
        (Some("2"), Some("3"))
    );
}

// ---------- Montée de schéma d'un vrai fichier V0.1 ----------

#[test]
fn a_v01_file_is_upgraded_on_a_verified_copy_and_keeps_its_world() {
    let d = tempdir().unwrap();
    let p = d.path().join("ancien.fws");
    drop(Store::open_raw(&p).unwrap()); // fichier v0
    migrate_file(&p, 1).unwrap(); // tel que la V0.1 l'aurait créé
    {
        let raw = Store::open_raw(&p).unwrap();
        raw.conn().execute_batch(
            "INSERT INTO world (id, uid, name, root_seed, provenance, engine_version, created_at_utc) \
             VALUES (1, 'w-old', 'Monde de la V0.1', 7, 'synthetic', '0.1.0', 'unix:0'); \
             INSERT INTO world_event (idempotency_key, world_day, kind, payload_json, engine_version) VALUES ('k1', 0, 'x', '{}', '0.1.0');",
        ).unwrap();
    }
    let s = Store::open(&p).unwrap();
    assert_eq!(s.schema_version().unwrap(), LATEST_SCHEMA);
    assert_eq!(s.world().unwrap().name, "Monde de la V0.1");
    let e = s.events_between(WorldDay(0), WorldDay(0)).unwrap();
    assert_eq!(
        (e[0].priority.0, e[0].entity_uid.as_str()),
        (100, ""),
        "valeurs par défaut des nouvelles colonnes"
    );
    assert!(
        d.path().join("ancien.avant-migration-v1").exists(),
        "copie de l'original absente"
    );
}

#[test]
fn going_back_from_v2_to_v1_is_refused_once_v2_data_exists() {
    let d = tempdir().unwrap();
    let (p, mut s) = new_world(d.path());
    s.add_ruleset_version(&rules(1, 0, None, "mfa")).unwrap();
    drop(s);
    assert!(migrate_file(&p, 1).is_err());
    assert_eq!(
        Store::open_raw(&p).unwrap().schema_version().unwrap(),
        LATEST_SCHEMA
    );
}

// ---------- Sauvegardes ----------

#[test]
fn a_snapshot_is_complete_and_verifiable() {
    let d = tempdir().unwrap();
    let (p, s) = new_world(d.path());
    let saves = Saves::for_world(&p);
    let m = saves
        .snapshot(&s, SnapshotKind::Restore, "Avant décision")
        .unwrap();
    assert_eq!(m.world_name, "Monde V0.2");
    assert_eq!(m.world_date, "2027-07-01");
    assert_eq!(m.sha256.len(), 64);
    saves.verify(&m).unwrap();
    assert_eq!(saves.list(SnapshotKind::Restore).unwrap(), vec![m]);
    assert!(saves.root().ends_with("monde.saves"));
}

#[test]
fn a_corrupted_snapshot_is_detected_and_cannot_be_loaded() {
    let d = tempdir().unwrap();
    let (p, mut s) = new_world(d.path());
    let saves = Saves::for_world(&p);
    let m = saves
        .snapshot(&s, SnapshotKind::Restore, "Point A")
        .unwrap();
    s.rename_world("Après le point A", "mfa").unwrap();
    drop(s);
    // Corruption volontaire d'un octet au milieu du fichier de sauvegarde.
    let f = saves.root().join("restore").join(format!("{}.fws", m.id));
    let mut bytes = std::fs::read(&f).unwrap();
    let mid = bytes.len() / 2;
    bytes[mid] ^= 0xFF;
    std::fs::write(&f, bytes).unwrap();
    assert!(matches!(saves.verify(&m), Err(StoreError::Integrity(_))));
    assert!(saves.restore(&m).is_err());
    // Le monde courant n'a pas bougé.
    assert_eq!(
        Store::open(&p).unwrap().world().unwrap().name,
        "Après le point A"
    );
}

#[test]
fn autosave_keeps_the_most_recent_and_purges_only_after_success() {
    let d = tempdir().unwrap();
    let (p, s) = new_world(d.path());
    let saves = Saves::for_world(&p);
    let mut ids = vec![];
    for _ in 0..AUTOSAVES_KEPT + 3 {
        ids.push(saves.autosave(&s).unwrap().id);
    }
    let kept: Vec<_> = saves
        .list(SnapshotKind::Auto)
        .unwrap()
        .into_iter()
        .map(|m| m.id)
        .collect();
    assert_eq!(kept.len(), AUTOSAVES_KEPT);
    let mut expected: Vec<_> = ids.iter().rev().take(AUTOSAVES_KEPT).cloned().collect();
    expected.sort();
    let mut k = kept.clone();
    k.sort();
    assert_eq!(k, expected, "les plus récentes doivent être gardées");
}

#[test]
fn loading_a_restore_point_puts_the_current_state_in_the_trash() {
    let d = tempdir().unwrap();
    let (p, mut s) = new_world(d.path());
    let saves = Saves::for_world(&p);
    let point = saves
        .snapshot(&s, SnapshotKind::Restore, "Avant renommage")
        .unwrap();
    s.rename_world("Nom après le point", "mfa").unwrap();
    drop(s);
    let trashed = saves.restore(&point).unwrap();
    assert_eq!(Store::open(&p).unwrap().world().unwrap().name, "Monde V0.2");
    // L'état quitté est récupérable depuis la corbeille.
    assert_eq!(trashed.world_name, "Nom après le point");
    assert_eq!(
        saves.list(SnapshotKind::Trash).unwrap(),
        vec![trashed.clone()]
    );
    saves.restore(&trashed).unwrap();
    assert_eq!(
        Store::open(&p).unwrap().world().unwrap().name,
        "Nom après le point"
    );
    // Et l'état qu'on vient de quitter est à son tour dans la corbeille : rien n'est perdu.
    assert_eq!(saves.list(SnapshotKind::Trash).unwrap().len(), 2);
}

#[test]
fn trash_is_purged_after_30_days_only() {
    let d = tempdir().unwrap();
    let (p, s) = new_world(d.path());
    let saves = Saves::for_world(&p);
    let m = saves.snapshot(&s, SnapshotKind::Trash, "test").unwrap();
    assert_eq!(
        saves
            .purge_trash(m.created_unix + (TRASH_DAYS - 1) * 86_400)
            .unwrap(),
        0
    );
    assert_eq!(
        saves
            .purge_trash(m.created_unix + TRASH_DAYS * 86_400 + 1)
            .unwrap(),
        1
    );
    assert!(saves.list(SnapshotKind::Trash).unwrap().is_empty());
    // Les points de restauration ne sont jamais purgés automatiquement.
    saves.snapshot(&s, SnapshotKind::Restore, "garder").unwrap();
    saves.purge_trash(i64::MAX / 2).unwrap();
    assert_eq!(saves.list(SnapshotKind::Restore).unwrap().len(), 1);
}

#[test]
fn a_sandbox_is_isolated_and_can_never_replace_the_main_world() {
    let d = tempdir().unwrap();
    let (p, s) = new_world(d.path());
    let sb_path = Saves::create_sandbox(&s, &d.path().join("Bacs a sable"), "essai").unwrap();
    drop(s);
    let mut sb = Store::open(&sb_path).unwrap();
    assert_eq!(sb.world().unwrap().provenance, "sandbox");
    sb.rename_world("Modifié dans le bac à sable", "mfa")
        .unwrap();
    // Le monde principal n'a pas bougé.
    assert_eq!(Store::open(&p).unwrap().world().unwrap().name, "Monde V0.2");
    // Un instantané du bac à sable ne peut pas être chargé dans le monde principal.
    let sb_saves = Saves::for_world(&sb_path);
    let sb_point = sb_saves
        .snapshot(&sb, SnapshotKind::Restore, "bac")
        .unwrap();
    drop(sb);
    let main_saves = Saves::for_world(&p);
    let dest = main_saves.root().join("restore");
    std::fs::create_dir_all(&dest).unwrap();
    for ext in ["fws", "json"] {
        std::fs::copy(
            sb_saves
                .root()
                .join("restore")
                .join(format!("{}.{ext}", sb_point.id)),
            dest.join(format!("{}.{ext}", sb_point.id)),
        )
        .unwrap();
    }
    let smuggled = main_saves.list(SnapshotKind::Restore).unwrap().remove(0);
    assert!(matches!(
        main_saves.restore(&smuggled),
        Err(StoreError::Invalid(_))
    ));
    assert_eq!(Store::open(&p).unwrap().world().unwrap().name, "Monde V0.2");
}

#[test]
fn a_corrupted_world_is_never_snapshotted() {
    let d = tempdir().unwrap();
    let (p, s) = new_world(d.path());
    let saves = Saves::for_world(&p);
    let good = saves.autosave(&s).unwrap();
    drop(s);
    // Corrompt le monde courant (pages de données), puis tente une sauvegarde automatique.
    let mut bytes = std::fs::read(&p).unwrap();
    let n = bytes.len();
    for b in bytes.iter_mut().skip(4096).take(n.saturating_sub(8192)) {
        *b = 0xAB;
    }
    std::fs::write(&p, bytes).unwrap();
    let opened = Store::open_raw(&p).and_then(|s| saves.autosave(&s));
    assert!(opened.is_err(), "sauvegarde d'un monde corrompu acceptée");
    // La sauvegarde saine précédente est intacte.
    assert_eq!(saves.list(SnapshotKind::Auto).unwrap(), vec![good.clone()]);
    saves.verify(&good).unwrap();
}
