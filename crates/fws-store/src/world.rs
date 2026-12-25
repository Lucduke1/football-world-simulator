use crate::{map_busy, Result, Store, StoreError};
use fws_core::{Provenance, WorldDay, ENGINE_VERSION};
use rusqlite::{params, OptionalExtension};
use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct WorldInfo {
    pub uid: String,
    pub name: String,
    pub root_seed: u64,
    pub provenance: String,
    pub current_day: i64,
    pub current_date: String,
    pub currency: String,
    pub engine_version: String,
    pub schema_version: u32,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct EditEntry {
    pub world_day: i64,
    pub actor: String,
    pub role: String,
    pub entity: String,
    pub entity_uid: String,
    pub field: String,
    pub old_value: Option<String>,
    pub new_value: Option<String>,
}

/// Horodatage UTC sans dépendance : utilisé uniquement pour le journal, jamais par le moteur.
fn now_utc() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("unix:{secs}")
}

const ROLES: &[&str] = &[
    "mfa",
    "president",
    "efl_manager",
    "player",
    "observer",
    "system",
];

impl Store {
    /// Crée le monde de ce fichier. Un fichier ne contient qu'un monde.
    pub fn create_world(
        &mut self,
        uid: &str,
        name: &str,
        root_seed: u64,
        provenance: Provenance,
    ) -> Result<WorldInfo> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 120 {
            return Err(StoreError::Invalid(
                "le nom du monde doit faire de 1 à 120 caractères".into(),
            ));
        }
        let tx = self
            .conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .map_err(map_busy)?;
        tx.execute(
            "INSERT INTO world (id, uid, name, root_seed, provenance, engine_version, created_at_utc) VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6)",
            params![uid, name, root_seed as i64, provenance.as_str(), ENGINE_VERSION, now_utc()],
        )?;
        tx.execute(
            "INSERT INTO edit_log (at_utc, world_day, actor, role, entity, entity_uid, field, old_value, new_value) VALUES (?1, 0, 'user', 'system', 'world', ?2, 'created', NULL, ?3)",
            params![now_utc(), uid, name],
        )?;
        tx.commit()?;
        self.world()
    }

    pub fn world(&self) -> Result<WorldInfo> {
        let schema = self.schema_version()?;
        self.conn
            .query_row(
                "SELECT uid, name, root_seed, provenance, current_day, currency, engine_version FROM world WHERE id = 1",
                [],
                |r| {
                    let day: i64 = r.get(4)?;
                    Ok(WorldInfo {
                        uid: r.get(0)?,
                        name: r.get(1)?,
                        root_seed: r.get::<_, i64>(2)? as u64,
                        provenance: r.get(3)?,
                        current_day: day,
                        current_date: WorldDay(day).to_civil().to_string(),
                        currency: r.get(5)?,
                        engine_version: r.get(6)?,
                        schema_version: schema,
                    })
                },
            )
            .optional()?
            .ok_or(StoreError::NoWorld)
    }

    /// Renomme le monde et l'inscrit au journal, dans la même transaction.
    pub fn rename_world(&mut self, new_name: &str, role: &str) -> Result<WorldInfo> {
        if !ROLES.contains(&role) {
            return Err(StoreError::Invalid(format!("rôle inconnu : {role}")));
        }
        let new_name = new_name.trim();
        if new_name.is_empty() || new_name.chars().count() > 120 {
            return Err(StoreError::Invalid(
                "le nom du monde doit faire de 1 à 120 caractères".into(),
            ));
        }
        let before = self.world()?;
        let tx = self
            .conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .map_err(map_busy)?;
        tx.execute("UPDATE world SET name = ?1 WHERE id = 1", params![new_name])?;
        tx.execute(
            "INSERT INTO edit_log (at_utc, world_day, actor, role, entity, entity_uid, field, old_value, new_value) VALUES (?1, ?2, 'user', ?3, 'world', ?4, 'name', ?5, ?6)",
            params![now_utc(), before.current_day, role, before.uid, before.name, new_name],
        )?;
        tx.commit()?;
        self.world()
    }

    pub fn edit_log(&self) -> Result<Vec<EditEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT world_day, actor, role, entity, entity_uid, field, old_value, new_value FROM edit_log ORDER BY id",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(EditEntry {
                world_day: r.get(0)?,
                actor: r.get(1)?,
                role: r.get(2)?,
                entity: r.get(3)?,
                entity_uid: r.get(4)?,
                field: r.get(5)?,
                old_value: r.get(6)?,
                new_value: r.get(7)?,
            })
        })?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }

    /// Ajoute un événement ; renvoie `false` s'il existait déjà (rejeu sans doublon, §119).
    pub fn append_event(
        &mut self,
        key: &str,
        day: WorldDay,
        kind: &str,
        payload_json: &str,
    ) -> Result<bool> {
        let n = self.conn.execute(
            "INSERT OR IGNORE INTO world_event (idempotency_key, world_day, kind, payload_json, engine_version) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![key, day.0, kind, payload_json, ENGINE_VERSION],
        ).map_err(map_busy)?;
        Ok(n == 1)
    }

    pub fn event_count(&self) -> Result<i64> {
        Ok(self
            .conn
            .query_row("SELECT count(*) FROM world_event", [], |r| r.get(0))?)
    }
}
