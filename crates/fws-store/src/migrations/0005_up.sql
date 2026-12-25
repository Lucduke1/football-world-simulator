-- Migration 5 (V0.10) : historique de carrière, une ligne par joueur et par saison, en lecture seule.
CREATE TABLE player_season (
    season      INTEGER NOT NULL,
    player_uid  TEXT    NOT NULL,
    json        TEXT    NOT NULL,
    PRIMARY KEY (player_uid, season)
) WITHOUT ROWID;
CREATE INDEX idx_transfer_player ON transfer_log(player_uid);
-- Le « Ballon d'Or de Miréva » est retiré du jeu : ses annonces disparaissent des actualités.
DELETE FROM news WHERE title LIKE '%Ballon d''Or%' OR body LIKE '%Ballon d''Or%';
