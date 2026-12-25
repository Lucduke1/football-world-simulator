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

Modèle cible complet (≈ 37 tables) : audit de conception, section « Modèle de données ».
