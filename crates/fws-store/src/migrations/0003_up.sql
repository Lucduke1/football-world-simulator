-- Migration 3 : pyramide, clubs, stades, joueurs, personnel, journal des imports (V0.3).

CREATE TABLE division (
    id     TEXT    PRIMARY KEY,
    level  INTEGER NOT NULL CHECK (level BETWEEN 1 AND 99),
    name   TEXT    NOT NULL
);

CREATE TABLE division_group (
    division_id  TEXT    NOT NULL REFERENCES division(id),
    letter       TEXT    NOT NULL,
    size         INTEGER NOT NULL CHECK (size BETWEEN 1 AND 20),
    PRIMARY KEY (division_id, letter)
);

-- Journal des imports (§121, dossier section 8) : quel fichier, quand, par quel rôle, avec quel rapport.
CREATE TABLE import_batch (
    id            INTEGER PRIMARY KEY,
    at_utc        TEXT    NOT NULL,
    world_day     INTEGER NOT NULL,
    role          TEXT    NOT NULL,
    file_name     TEXT    NOT NULL,
    sha256        TEXT    NOT NULL,
    source_copy   TEXT,
    report_json   TEXT    NOT NULL,
    outcome_json  TEXT    NOT NULL
);

-- Provenance de chaque ligne : officielle (fournie par l'utilisateur), générée par le jeu, ou synthétique (développement).
CREATE TABLE club (
    id                INTEGER PRIMARY KEY,
    uid               TEXT    NOT NULL UNIQUE,
    name              TEXT,
    division_id       TEXT    NOT NULL,
    group_letter      TEXT    NOT NULL,
    city              TEXT,
    stadium_name      TEXT,
    stadium_capacity  INTEGER CHECK (stadium_capacity IS NULL OR stadium_capacity >= 0),
    honours           TEXT,
    colors            TEXT,
    nickname          TEXT,
    logo_file         TEXT,
    notes             TEXT,
    provenance        TEXT    NOT NULL CHECK (provenance IN ('official', 'generated', 'synthetic')),
    import_batch      INTEGER REFERENCES import_batch(id),
    FOREIGN KEY (division_id, group_letter) REFERENCES division_group(division_id, letter)
);
CREATE INDEX idx_club_group ON club(division_id, group_letter);

-- Un groupe ne peut jamais dépasser sa taille, quel que soit le chemin d'écriture.
CREATE TRIGGER club_group_capacity_insert BEFORE INSERT ON club
WHEN (SELECT count(*) FROM club WHERE division_id = NEW.division_id AND group_letter = NEW.group_letter)
     >= (SELECT size FROM division_group WHERE division_id = NEW.division_id AND letter = NEW.group_letter)
BEGIN SELECT RAISE(ABORT, 'groupe complet'); END;
CREATE TRIGGER club_group_capacity_update BEFORE UPDATE OF division_id, group_letter ON club
WHEN (NEW.division_id <> OLD.division_id OR NEW.group_letter <> OLD.group_letter)
 AND (SELECT count(*) FROM club WHERE division_id = NEW.division_id AND group_letter = NEW.group_letter)
     >= (SELECT size FROM division_group WHERE division_id = NEW.division_id AND letter = NEW.group_letter)
BEGIN SELECT RAISE(ABORT, 'groupe complet'); END;

CREATE TABLE stadium (
    id            INTEGER PRIMARY KEY,
    uid           TEXT    NOT NULL UNIQUE,
    name          TEXT    NOT NULL,
    city          TEXT,
    capacity      INTEGER CHECK (capacity IS NULL OR capacity >= 0),
    club_uid      TEXT    REFERENCES club(uid),
    year_built    INTEGER,
    notes         TEXT,
    provenance    TEXT    NOT NULL CHECK (provenance IN ('official', 'generated', 'synthetic')),
    import_batch  INTEGER REFERENCES import_batch(id)
);

-- Identité des joueurs. GEN, potentiel et attributs sont conservés tels que fournis (texte),
-- en attendant l'échelle et la formule (D-09, D-10, V0.7).
CREATE TABLE player (
    id               INTEGER PRIMARY KEY,
    uid              TEXT    NOT NULL UNIQUE,
    full_name        TEXT    NOT NULL,
    birth_date       TEXT,
    nationality      TEXT,
    main_position    TEXT,
    second_position  TEXT,
    strong_foot      TEXT    CHECK (strong_foot IS NULL OR strong_foot IN ('left', 'right', 'both')),
    club_uid         TEXT    REFERENCES club(uid),
    gen_raw          TEXT,
    potential_raw    TEXT,
    attributes_raw   TEXT,
    portrait_file    TEXT,
    notes            TEXT,
    provenance       TEXT    NOT NULL CHECK (provenance IN ('official', 'generated', 'synthetic')),
    import_batch     INTEGER REFERENCES import_batch(id)
);
CREATE INDEX idx_player_club ON player(club_uid);

CREATE TABLE staff (
    id            INTEGER PRIMARY KEY,
    uid           TEXT    NOT NULL UNIQUE,
    full_name     TEXT    NOT NULL,
    role          TEXT,
    birth_date    TEXT,
    nationality   TEXT,
    club_uid      TEXT    REFERENCES club(uid),
    notes         TEXT,
    provenance    TEXT    NOT NULL CHECK (provenance IN ('official', 'generated', 'synthetic')),
    import_batch  INTEGER REFERENCES import_batch(id)
);
