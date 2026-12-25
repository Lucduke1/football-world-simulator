//! Persistance des contrats d'interface : événements ordonnés, règlements, calendrier, corrections.

use crate::world::now_utc;
use crate::{map_busy, Result, Store, StoreError};
use fws_core::contracts::{
    CalendarEntry, CalendarKind, Correction, EventEnvelope, EventKey, Priority, RulesetVersion,
};
use fws_core::{WorldDay, ENGINE_VERSION};
use rusqlite::params;

impl Store {
    /// Ajoute un événement ; `false` s'il existait déjà (même clé d'idempotence).
    pub fn append_envelope(&mut self, e: &EventEnvelope) -> Result<bool> {
        let n = self
            .conn
            .execute(
                "INSERT OR IGNORE INTO world_event (idempotency_key, world_day, priority, entity_uid, kind, payload_json, engine_version) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![e.key.0, e.day.0, e.priority.0, e.entity_uid, e.kind, e.payload_json, ENGINE_VERSION],
            )
            .map_err(map_busy)?;
        Ok(n == 1)
    }

    /// Événements d'une période, dans l'ordre déterministe (jour, priorité, entité, clé).
    pub fn events_between(&self, from: WorldDay, to: WorldDay) -> Result<Vec<EventEnvelope>> {
        let mut st = self.conn.prepare(
            "SELECT idempotency_key, world_day, priority, entity_uid, kind, payload_json FROM world_event \
             WHERE world_day BETWEEN ?1 AND ?2 ORDER BY world_day, priority, entity_uid, idempotency_key",
        )?;
        let rows = st.query_map(params![from.0, to.0], |r| {
            Ok(EventEnvelope {
                key: EventKey(r.get(0)?),
                day: WorldDay(r.get(1)?),
                priority: Priority(r.get(2)?),
                entity_uid: r.get(3)?,
                kind: r.get(4)?,
                payload_json: r.get(5)?,
            })
        })?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }

    pub fn ruleset_versions(&self, ruleset_id: &str) -> Result<Vec<RulesetVersion>> {
        let mut st = self.conn.prepare(
            "SELECT ruleset_id, version, effective_from, effective_to, params_json, decided_by_role \
             FROM ruleset_version WHERE ruleset_id = ?1 ORDER BY version",
        )?;
        let rows = st.query_map(params![ruleset_id], |r| {
            Ok(RulesetVersion {
                ruleset_id: r.get(0)?,
                version: r.get(1)?,
                effective_from: WorldDay(r.get(2)?),
                effective_to: r.get::<_, Option<i64>>(3)?.map(WorldDay),
                params_json: r.get(4)?,
                decided_by_role: r.get(5)?,
            })
        })?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }

    /// Enregistre une nouvelle version de règlement (MFA seule, sans chevauchement) et la journalise.
    pub fn add_ruleset_version(&mut self, v: &RulesetVersion) -> Result<()> {
        let existing = self.ruleset_versions(&v.ruleset_id)?;
        v.validate_against(&existing)
            .map_err(|e| StoreError::Invalid(e.to_string()))?;
        let day = self.world()?.current_day;
        let tx = self
            .conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .map_err(map_busy)?;
        tx.execute(
            "INSERT INTO ruleset_version (ruleset_id, version, effective_from, effective_to, params_json, decided_by_role, decided_at_utc) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![v.ruleset_id, v.version, v.effective_from.0, v.effective_to.map(|d| d.0), v.params_json, v.decided_by_role, now_utc()],
        )?;
        tx.execute(
            "INSERT INTO edit_log (at_utc, world_day, actor, role, entity, entity_uid, field, old_value, new_value) \
             VALUES (?1, ?2, 'user', 'mfa', 'ruleset', ?3, 'version', NULL, ?4)",
            params![now_utc(), day, v.ruleset_id, v.version.to_string()],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Règlement applicable à un jour donné.
    pub fn applicable_ruleset(
        &self,
        ruleset_id: &str,
        day: WorldDay,
    ) -> Result<Option<RulesetVersion>> {
        let all = self.ruleset_versions(ruleset_id)?;
        Ok(fws_core::contracts::applicable_version(&all, ruleset_id, day).cloned())
    }

    pub fn add_calendar_entry(&mut self, e: &CalendarEntry) -> Result<()> {
        if e.minute.is_some_and(|m| m > 1439) {
            return Err(StoreError::Invalid("minute hors de la journée".into()));
        }
        let entities = serde_json::to_string(&e.entity_uids).expect("liste sérialisable");
        self.conn
            .execute(
                "INSERT INTO calendar_entry (uid, day, minute, kind, title, entity_uids_json) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![e.uid, e.day.0, e.minute, e.kind.as_str(), e.title, entities],
            )
            .map_err(map_busy)?;
        Ok(())
    }

    /// Entrées du calendrier entre deux jours inclus, ordonnées (jour, minute, uid).
    pub fn calendar_between(&self, from: WorldDay, to: WorldDay) -> Result<Vec<CalendarEntry>> {
        let mut st = self.conn.prepare(
            "SELECT uid, day, minute, kind, title, entity_uids_json FROM calendar_entry \
             WHERE day BETWEEN ?1 AND ?2 ORDER BY day, minute IS NULL, minute, uid",
        )?;
        let rows = st.query_map(params![from.0, to.0], |r| {
            let kind: String = r.get(3)?;
            let entities: String = r.get(5)?;
            Ok(CalendarEntry {
                uid: r.get(0)?,
                day: WorldDay(r.get(1)?),
                minute: r.get(2)?,
                kind: CalendarKind::parse(&kind).unwrap_or(CalendarKind::InstitutionalEvent),
                title: r.get(4)?,
                entity_uids: serde_json::from_str(&entities).unwrap_or_default(),
            })
        })?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }

    /// Enregistre une correction historique (D-33) et la journalise. L'application de la correction
    /// à la donnée et le recalcul des agrégats listés reviennent au module propriétaire de la donnée.
    pub fn record_correction(&mut self, c: &Correction) -> Result<()> {
        c.validate()
            .map_err(|e| StoreError::Invalid(e.to_string()))?;
        let recompute = serde_json::to_string(&c.recompute).expect("liste sérialisable");
        let tx = self
            .conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .map_err(map_busy)?;
        tx.execute(
            "INSERT INTO history_correction (uid, decided_on, decided_by_role, entity, entity_uid, field, old_value, new_value, reason, recompute_json, at_utc) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![c.uid, c.decided_on.0, c.decided_by_role, c.entity, c.entity_uid, c.field, c.old_value, c.new_value, c.reason, recompute, now_utc()],
        )?;
        tx.execute(
            "INSERT INTO edit_log (at_utc, world_day, actor, role, entity, entity_uid, field, old_value, new_value) \
             VALUES (?1, ?2, 'user', 'mfa', ?3, ?4, ?5, ?6, ?7)",
            params![now_utc(), c.decided_on.0, c.entity, c.entity_uid, c.field, c.old_value, c.new_value],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn corrections_for(&self, entity: &str, entity_uid: &str) -> Result<Vec<Correction>> {
        let mut st = self.conn.prepare(
            "SELECT uid, decided_on, decided_by_role, entity, entity_uid, field, old_value, new_value, reason, recompute_json \
             FROM history_correction WHERE entity = ?1 AND entity_uid = ?2 ORDER BY id",
        )?;
        let rows = st.query_map(params![entity, entity_uid], |r| {
            let recompute: String = r.get(9)?;
            Ok(Correction {
                uid: r.get(0)?,
                decided_on: WorldDay(r.get(1)?),
                decided_by_role: r.get(2)?,
                entity: r.get(3)?,
                entity_uid: r.get(4)?,
                field: r.get(5)?,
                old_value: r.get(6)?,
                new_value: r.get(7)?,
                reason: r.get(8)?,
                recompute: serde_json::from_str(&recompute).unwrap_or_default(),
            })
        })?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }
}
