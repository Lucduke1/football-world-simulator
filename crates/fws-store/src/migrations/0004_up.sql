-- Migration 4 : monde simulé (V0.4). L'état courant est conservé en un seul document (sim_state) ;
-- l'historique (résultats, finances, transferts, actualités, saisons) est en tables, en ajout seul.
CREATE TABLE sim_state (
    id          INTEGER PRIMARY KEY CHECK (id = 1),
    season      INTEGER NOT NULL,
    day         INTEGER NOT NULL,
    state_json  TEXT    NOT NULL,
    saved_at    TEXT    NOT NULL
);
CREATE TABLE match_result (
    season       INTEGER NOT NULL,
    fixture_id   INTEGER NOT NULL,
    day          INTEGER NOT NULL,
    competition  TEXT    NOT NULL,
    home_uid     TEXT    NOT NULL,
    away_uid     TEXT    NOT NULL,
    home_goals   INTEGER NOT NULL,
    away_goals   INTEGER NOT NULL,
    result_json  TEXT    NOT NULL,
    PRIMARY KEY (season, fixture_id)
);
CREATE INDEX idx_match_result_club ON match_result(home_uid, away_uid);
CREATE INDEX idx_match_result_day ON match_result(day);
CREATE TABLE ledger (
    id        INTEGER PRIMARY KEY,
    day       INTEGER NOT NULL,
    club_uid  TEXT    NOT NULL,
    amount    INTEGER NOT NULL,
    kind      TEXT    NOT NULL,
    label     TEXT    NOT NULL
);
CREATE INDEX idx_ledger_club ON ledger(club_uid, day);
CREATE TABLE transfer_log (
    id          INTEGER PRIMARY KEY,
    day         INTEGER NOT NULL,
    player_uid  TEXT    NOT NULL,
    player_name TEXT    NOT NULL,
    from_uid    TEXT,
    to_uid      TEXT    NOT NULL,
    fee         INTEGER NOT NULL,
    kind        TEXT    NOT NULL
);
CREATE TABLE news (
    id        INTEGER PRIMARY KEY,
    day       INTEGER NOT NULL,
    category  TEXT    NOT NULL,
    title     TEXT    NOT NULL,
    body      TEXT    NOT NULL
);
CREATE INDEX idx_news_day ON news(day);
CREATE TABLE season_archive (
    season    INTEGER PRIMARY KEY,
    json      TEXT    NOT NULL
);
CREATE TRIGGER ledger_append_only BEFORE UPDATE ON ledger BEGIN SELECT RAISE(ABORT, 'ledger est en ajout seul'); END;
CREATE TRIGGER ledger_no_delete BEFORE DELETE ON ledger BEGIN SELECT RAISE(ABORT, 'ledger est en ajout seul'); END;
