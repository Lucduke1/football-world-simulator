DROP TRIGGER IF EXISTS history_correction_append_only_delete;
DROP TRIGGER IF EXISTS history_correction_append_only_update;
DROP TABLE IF EXISTS history_correction;
DROP TABLE IF EXISTS calendar_entry;
DROP TRIGGER IF EXISTS ruleset_version_immutable;
DROP TABLE IF EXISTS ruleset_version;
DROP INDEX IF EXISTS idx_world_event_order;
ALTER TABLE world_event DROP COLUMN entity_uid;
ALTER TABLE world_event DROP COLUMN priority;
