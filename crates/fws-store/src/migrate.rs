use crate::{map_busy, migrating_path, Result, StoreError};
use rusqlite::Connection;
use std::path::Path;

pub struct Migration {
    pub version: u32,
    pub up: &'static str,
    /// `None` quand le retour en arrière n'est pas possible sans perte : il est alors refusé.
    pub down: Option<&'static str>,
    /// Requête qui compte les lignes que le retour en arrière ferait perdre.
    /// Si elle renvoie plus de zéro, le retour est refusé (§100 : pas de perte silencieuse).
    pub down_loses: Option<&'static str>,
}

pub const MIGRATIONS: &[Migration] = &[Migration {
    version: 1,
    up: include_str!("migrations/0001_up.sql"),
    down: Some(include_str!("migrations/0001_down.sql")),
    down_loses: Some("SELECT (SELECT count(*) FROM world) + (SELECT count(*) FROM world_event)"),
}, Migration {
    version: 2,
    up: include_str!("migrations/0002_up.sql"),
    down: Some(include_str!("migrations/0002_down.sql")),
    down_loses: Some(
        "SELECT (SELECT count(*) FROM ruleset_version) + (SELECT count(*) FROM calendar_entry) \
         + (SELECT count(*) FROM history_correction) \
         + (SELECT count(*) FROM world_event WHERE priority <> 100 OR entity_uid <> '')",
    ),
}, Migration {
    version: 3,
    up: include_str!("migrations/0003_up.sql"),
    down: Some(include_str!("migrations/0003_down.sql")),
    down_loses: Some(
        "SELECT (SELECT count(*) FROM division) + (SELECT count(*) FROM club) + (SELECT count(*) FROM player) + (SELECT count(*) FROM stadium) \
         + (SELECT count(*) FROM staff) + (SELECT count(*) FROM import_batch)",
    ),
}, Migration {
    version: 4,
    up: include_str!("migrations/0004_up.sql"),
    down: Some(include_str!("migrations/0004_down.sql")),
    down_loses: Some("SELECT (SELECT count(*) FROM sim_state) + (SELECT count(*) FROM match_result) + (SELECT count(*) FROM news)"),
}, Migration {
    version: 5,
    up: include_str!("migrations/0005_up.sql"),
    down: Some(include_str!("migrations/0005_down.sql")),
    down_loses: Some("SELECT count(*) FROM player_season"),
}];

pub const LATEST_SCHEMA: u32 = 5;

pub(crate) fn version(conn: &Connection) -> Result<u32> {
    Ok(conn.pragma_query_value(None, "user_version", |r| r.get::<_, u32>(0))?)
}

pub(crate) fn check_integrity(conn: &Connection) -> Result<()> {
    let ok: String = conn.query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
    if ok != "ok" {
        return Err(StoreError::Integrity(ok));
    }
    let mut stmt = conn.prepare("PRAGMA foreign_key_check")?;
    let bad = stmt
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    if !bad.is_empty() {
        return Err(StoreError::Integrity(format!(
            "clés étrangères rompues dans : {}",
            bad.join(", ")
        )));
    }
    Ok(())
}

/// Applique les migrations de `from` vers `to` (montée ou descente), dans une transaction.
pub(crate) fn apply_in_place(conn: &mut Connection, from: u32, to: u32) -> Result<()> {
    if to > LATEST_SCHEMA {
        return Err(StoreError::SchemaTooNew {
            found: to,
            known: LATEST_SCHEMA,
        });
    }
    let tx = conn
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .map_err(map_busy)?;
    if from < to {
        for m in MIGRATIONS
            .iter()
            .filter(|m| m.version > from && m.version <= to)
        {
            tx.execute_batch(m.up)?;
        }
    } else {
        for m in MIGRATIONS
            .iter()
            .rev()
            .filter(|m| m.version <= from && m.version > to)
        {
            let down = m.down.ok_or_else(|| StoreError::Migration {
                from,
                to,
                reason: format!("la migration {} n'a pas de retour possible", m.version),
            })?;
            if let Some(q) = m.down_loses {
                let lost: i64 = tx.query_row(q, [], |r| r.get(0))?;
                if lost > 0 {
                    return Err(StoreError::Migration {
                        from, to,
                        reason: format!("le retour en arrière ferait perdre {lost} ligne(s) de données ; utilisez un point de restauration compatible"),
                    });
                }
            }
            tx.execute_batch(down)?;
        }
    }
    tx.pragma_update(None, "user_version", to)?;
    tx.commit()?;
    Ok(())
}

thread_local! {
    /// Point d'arrêt de test : simule une coupure à l'étape nommée. Propre au fil courant,
    /// donc sans effet sur les autres tests ni en production.
    pub(crate) static FAIL_AT: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
}

fn maybe_fail(step: &'static str) -> Result<()> {
    if FAIL_AT.with(|f| f.get()) == Some(step) {
        return Err(StoreError::Migration {
            from: 0,
            to: 0,
            reason: format!("coupure simulée à l'étape {step}"),
        });
    }
    Ok(())
}

/// Migre un fichier existant sans jamais toucher l'original avant que la copie soit vérifiée (§120).
///
/// 1. copie cohérente de l'original (API de sauvegarde SQLite) vers `<fichier>.fws-migrating` ;
/// 2. migration de la copie ;
/// 3. vérification d'intégrité de la copie ;
/// 4. l'original est conservé en `<fichier>.avant-migration-v<N>` ; la copie prend sa place.
pub fn migrate_file(path: &Path, to: u32) -> Result<()> {
    let current = {
        let conn = crate::Store::connect(path)?;
        let v = version(&conn)?;
        if v > LATEST_SCHEMA {
            return Err(StoreError::SchemaTooNew {
                found: v,
                known: LATEST_SCHEMA,
            });
        }
        v
    };
    if current == to {
        return Ok(());
    }
    let tmp = migrating_path(path);
    let result = (|| -> Result<()> {
        {
            let src = crate::Store::connect(path)?;
            let mut dst = Connection::open(&tmp)?;
            rusqlite::backup::Backup::new(&src, &mut dst)?.run_to_completion(
                256,
                std::time::Duration::ZERO,
                None,
            )?;
        }
        maybe_fail("after_copy")?;
        let mut conn = Connection::open(&tmp)?;
        apply_in_place(&mut conn, current, to)?;
        maybe_fail("after_migrate")?;
        check_integrity(&conn)?;
        conn.pragma_update(None, "journal_mode", "DELETE")?; // copie autonome, sans -wal
        drop(conn);
        maybe_fail("before_swap")?;
        let backup = path.with_extension(format!("avant-migration-v{current}"));
        std::fs::copy(path, &backup)?;
        for ext in ["-wal", "-shm"] {
            let side = std::path::PathBuf::from(format!("{}{ext}", path.display()));
            if side.exists() {
                std::fs::remove_file(side)?;
            }
        }
        std::fs::rename(&tmp, path)?;
        Ok(())
    })();
    if result.is_err() && tmp.exists() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}
