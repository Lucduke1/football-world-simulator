-- Migration 2 : contrats d'interface (V0.2).

-- Ordre déterministe des événements simultanés (§119) : jour, priorité, entité, clé.
ALTER TABLE world_event ADD COLUMN priority INTEGER NOT NULL DEFAULT 100;
ALTER TABLE world_event ADD COLUMN entity_uid TEXT NOT NULL DEFAULT '';
CREATE INDEX idx_world_event_order ON world_event(world_day, priority, entity_uid, idempotency_key);

-- Règlements versionnés avec dates d'effet (§21, §65, §117). Seule la MFA les établit.
CREATE TABLE ruleset_version (
    id               INTEGER PRIMARY KEY,
    ruleset_id       TEXT    NOT NULL,
    version          INTEGER NOT NULL CHECK (version >= 1),
    effective_from   INTEGER NOT NULL,
    effective_to     INTEGER,
    params_json      TEXT    NOT NULL,
    decided_by_role  TEXT    NOT NULL CHECK (decided_by_role = 'mfa'),
    decided_at_utc   TEXT    NOT NULL,
    UNIQUE (ruleset_id, version),
    CHECK (effective_to IS NULL OR effective_to >= effective_from)
);
CREATE TRIGGER ruleset_version_immutable BEFORE UPDATE ON ruleset_version
BEGIN SELECT RAISE(ABORT, 'une version de règlement ne se modifie pas : en créer une nouvelle'); END;

-- Calendrier (§11).
CREATE TABLE calendar_entry (
    id                INTEGER PRIMARY KEY,
    uid               TEXT    NOT NULL UNIQUE,
    day               INTEGER NOT NULL,
    minute            INTEGER CHECK (minute IS NULL OR minute BETWEEN 0 AND 1439),
    kind              TEXT    NOT NULL CHECK (kind IN ('match','training','transfer_window_open','transfer_window_close',
                          'international_break','meeting','press_conference','institutional_event','contract_deadline','season_boundary')),
    title             TEXT    NOT NULL,
    entity_uids_json  TEXT    NOT NULL DEFAULT '[]'
);
CREATE INDEX idx_calendar_day ON calendar_entry(day, minute, uid);

-- Corrections historiques (D-33) : MFA seule, raison obligatoire, ajout seul.
CREATE TABLE history_correction (
    id               INTEGER PRIMARY KEY,
    uid              TEXT    NOT NULL UNIQUE,
    decided_on       INTEGER NOT NULL,
    decided_by_role  TEXT    NOT NULL CHECK (decided_by_role = 'mfa'),
    entity           TEXT    NOT NULL,
    entity_uid       TEXT    NOT NULL,
    field            TEXT    NOT NULL,
    old_value        TEXT    NOT NULL,
    new_value        TEXT    NOT NULL,
    reason           TEXT    NOT NULL CHECK (length(trim(reason)) > 0),
    recompute_json   TEXT    NOT NULL DEFAULT '[]',
    at_utc           TEXT    NOT NULL
);
CREATE INDEX idx_correction_entity ON history_correction(entity, entity_uid);
CREATE TRIGGER history_correction_append_only_update BEFORE UPDATE ON history_correction
BEGIN SELECT RAISE(ABORT, 'history_correction est en ajout seul'); END;
CREATE TRIGGER history_correction_append_only_delete BEFORE DELETE ON history_correction
BEGIN SELECT RAISE(ABORT, 'history_correction est en ajout seul'); END;
