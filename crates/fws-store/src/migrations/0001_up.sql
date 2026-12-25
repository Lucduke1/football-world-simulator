-- Migration 1 : socle de la V0.1.
-- Identifiants : entier interne pour les jointures, uid texte stable pour l'extérieur (§117).

CREATE TABLE world (
    id              INTEGER PRIMARY KEY CHECK (id = 1),      -- un fichier = un monde
    uid             TEXT    NOT NULL UNIQUE,
    name            TEXT    NOT NULL CHECK (length(name) BETWEEN 1 AND 120),
    root_seed       INTEGER NOT NULL,                         -- graine racine (§118)
    provenance      TEXT    NOT NULL CHECK (provenance IN ('official', 'synthetic', 'sandbox')),
    current_day     INTEGER NOT NULL DEFAULT 0,               -- jour de monde, 0 = 2027-07-01
    currency        TEXT    NOT NULL DEFAULT 'EUR' CHECK (currency = 'EUR'),  -- D-19
    engine_version  TEXT    NOT NULL,
    created_at_utc  TEXT    NOT NULL
);

-- Journal des actions (§99) : qui, quand, depuis quel rôle, quelle donnée, avant, après.
CREATE TABLE edit_log (
    id              INTEGER PRIMARY KEY,
    at_utc          TEXT    NOT NULL,
    world_day       INTEGER NOT NULL,
    actor           TEXT    NOT NULL,   -- 'user' ou 'engine'
    role            TEXT    NOT NULL,   -- mfa, president, efl_manager, player, observer, system
    entity          TEXT    NOT NULL,   -- ex. 'world'
    entity_uid      TEXT    NOT NULL,
    field           TEXT    NOT NULL,
    old_value       TEXT,
    new_value       TEXT
);
CREATE INDEX idx_edit_log_entity ON edit_log(entity, entity_uid);

-- Flux d'événements, en ajout seul (§117). La clé d'idempotence empêche tout doublon
-- lorsqu'un jour est rejoué après une coupure (§119).
CREATE TABLE world_event (
    id               INTEGER PRIMARY KEY,
    idempotency_key  TEXT    NOT NULL UNIQUE,
    world_day        INTEGER NOT NULL,
    kind             TEXT    NOT NULL,
    payload_json     TEXT    NOT NULL DEFAULT '{}',
    engine_version   TEXT    NOT NULL
);
CREATE INDEX idx_world_event_day ON world_event(world_day);

CREATE TRIGGER world_event_append_only_update BEFORE UPDATE ON world_event
BEGIN SELECT RAISE(ABORT, 'world_event est en ajout seul'); END;
CREATE TRIGGER world_event_append_only_delete BEFORE DELETE ON world_event
BEGIN SELECT RAISE(ABORT, 'world_event est en ajout seul'); END;
