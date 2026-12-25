# Base de données

Un fichier SQLite par monde (`.fws`), mode WAL, `foreign_keys = ON`, `synchronous = FULL`.
Version de schéma dans `PRAGMA user_version`.

## Schéma v1 (migration 0001)

| Table | Rôle | Contraintes |
| --- | --- | --- |
| `world` | Le monde du fichier : uid, nom, graine racine, provenance, jour courant, monnaie, version du moteur | une seule ligne (`id = 1`), `currency = 'EUR'`, provenance ∈ official / synthetic / sandbox |
| `edit_log` | Journal des actions : date, jour de monde, auteur, rôle, entité, champ, avant, après | index (entity, entity_uid) |
| `world_event` | Flux d'événements en ajout seul | `idempotency_key` unique ; déclencheurs qui refusent UPDATE et DELETE |

## Migrations

- `crates/fws-store/src/migrations/NNNN_up.sql` et `NNNN_down.sql`, déclarées dans `migrate.rs`.
- Un fichier neuf est migré sur place ; un fichier existant est migré sur une copie `.fws-migrating`,
  vérifiée (`integrity_check`, `foreign_key_check`), puis substituée. L'original est gardé en `.avant-migration-vN`.
- Une copie abandonnée (coupure) est supprimée à l'ouverture suivante.
- Un schéma plus récent que le logiciel est refusé sans toucher au fichier.
- Chaque migration déclare `down_loses` : si le retour en arrière ferait perdre des lignes, il est refusé.

## Schéma v2 (migration 0002)

| Table / changement | Rôle | Contraintes |
| --- | --- | --- |
| `world_event` + `priority`, `entity_uid` | Ordre déterministe (jour, priorité, entité, clé) | index `idx_world_event_order` |
| `ruleset_version` | Règlements versionnés, dates d'effet incluses | MFA seule ; (ruleset_id, version) unique ; non modifiable ; plages valides |
| `calendar_entry` | Calendrier | minute 0–1439 ; nature dans une liste fermée ; index (jour, minute, uid) |
| `history_correction` | Corrections du passé (D-33) | MFA seule ; raison non vide ; ajout seul |

Retour v2 → v1 refusé dès qu'une ligne propre à la v2 existe.

## Schéma v3 (migration 0003)

| Table | Rôle | Contraintes |
| --- | --- | --- |
| `division`, `division_group` | Pyramide inscrite dans le monde | groupes de 1 à 20 clubs |
| `club` | Clubs | uid unique ; (division, groupe) existant ; un déclencheur refuse tout dépassement de la taille du groupe ; provenance official / generated / synthetic |
| `stadium`, `player`, `staff` | Données importées | références aux clubs ; GEN, potentiel et attributs des joueurs en texte brut |
| `import_batch` | Journal des imports | fichier, empreinte, copie du source, rapport, résultat |

## Sauvegardes

`<dossier des mondes>/<nom>.saves/` : `auto/` (5 dernières), `restore/` (jamais purgées), `trash/` (30 jours), `imports/` (copies des fichiers importés).
Chaque instantané : `<id>.fws` (copie SQLite autonome, mode DELETE) + `<id>.json` (manifeste avec SHA-256, monde, date, schéma).

Modèle cible complet (≈ 37 tables) : audit de conception, section « Modèle de données ».
