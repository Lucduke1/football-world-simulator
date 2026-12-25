# Tests

`cargo test` exécute les tests du noyau (sans interface). L'interface se vérifie avec `npm run build` (typage strict).

## V0.1 — 22 tests automatiques

| Crate | Test | Vérifie |
| --- | --- | --- |
| fws-core | day_zero_is_first_of_july_2027 | Jour 0 = 2027-07-01 |
| fws-core | round_trip_over_two_centuries | Conversion jour ↔ date exacte de 2024 à 2227 |
| fws-core | known_dates | Années bissextiles, dates invalides refusées |
| fws-core | display_french | Format 1 234 567,89 € |
| fws-core | exact_sum | 10 millions d'additions de 0,10 € sans dérive |
| fws-rng | same_seed_same_path_same_sequence | Reproductibilité sur 3 flux × 1000 tirages |
| fws-rng | streams_are_independent | Flux et graines différents → suites différentes |
| fws-rng | frozen_reference_values | Algorithme inchangé (valeurs figées) |
| fws-rng | below_stays_in_range_and_is_roughly_uniform | Uniformité sur 100 000 tirages |
| fws-rng | unit_in_range | [0, 1) |
| fws-rng | shuffle_is_deterministic_and_a_permutation | Mélange reproductible (futurs tirages de groupes) |
| fws-store | new_file_is_at_latest_schema_and_holds_the_world | Création, schéma, monnaie, provenance |
| fws-store | reopening_preserves_everything | Réouverture fidèle |
| fws-store | migration_down_that_would_lose_data_is_refused | Pas de perte silencieuse |
| fws-store | migration_down_then_up_on_an_empty_base | Migration aller et retour |
| fws-store | schema_newer_than_software_is_refused_without_touching_the_file | Retour de version du logiciel bloqué |
| fws-store | crash_during_migration_leaves_the_original_intact | Coupure simulée à 3 étapes |
| fws-store | abandoned_migration_copy_is_discarded_on_open | Nettoyage après coupure |
| fws-store | second_writer_fails_cleanly | Écritures concurrentes |
| fws-store | rename_is_logged_with_role_old_and_new_value | Journal des actions |
| fws-store | events_are_idempotent_and_append_only | Pas de doublon, ajout seul |
| fws-store | only_one_world_per_file_and_invalid_names_refused | Contraintes |

## Tests manuels de la V0.1 (sur le PC Windows)

| Test | Procédure | Statut |
| --- | --- | --- |
| Installation | `cargo tauri build`, lancer l'installateur NSIS sur la machine | à faire |
| Démarrage hors ligne | Couper le réseau, lancer l'application, créer un monde | à faire |
| Coupure réelle | Tuer l'application (Gestionnaire des tâches) juste après un renommage, rouvrir | à faire |
| Résolutions | Captures en 1280×720, 1920×1080, 2560×1440, 3840×2160 | à faire |
| Désinstallation | Désinstaller, vérifier que `%APPDATA%\…\Mondes` est intact, réinstaller, rouvrir | à faire |

Limite connue : la coupure pendant migration est simulée dans le processus (point d'arrêt de test), pas par un arrêt brutal du processus.
