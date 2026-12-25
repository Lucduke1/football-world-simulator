# Tests

`cargo test` exécute les tests du noyau (sans interface). L'interface se vérifie avec `npm run build` (typage strict).

## Total au 2026-12-25 : 73 tests automatiques

V0.3 ajoute 30 tests : pyramide conforme au dossier et liaisons équilibrées, refus d'une liaison déséquilibrée,
noms de divisions sous toutes leurs formes, classement comparatif (ratios exacts, ordre des critères),
passage de saison sur 74 saisons × 3 graines, barrages et meilleur deuxième, lecture CSV (séparateur,
Windows-1252, numéros de ligne), JSON, refus de format, correspondance des colonnes (dont le modèle de l'utilisateur),
rapport d'erreurs par ligne, dates et nombres au format français, monde officiel refusé à partir du modèle vide,
monde officiel créé à partir d'un fichier complet, conflits jamais écrasés silencieusement, import refusé s'il y a une erreur,
références aux clubs déjà présents, 21e club refusé par la base.

## Total précédent : 43 tests automatiques

V0.2 ajoute 21 tests : contrats (ordre des événements, clés, calendrier, règlements, corrections D-33),
montée d'un fichier v1, refus de retour v2 → v1 avec données, instantané vérifiable, corruption détectée et
chargement refusé, rotation des sauvegardes automatiques, chargement avec passage en corbeille puis récupération,
purge à 30 jours, isolement du bac à sable, refus de sauvegarder un monde corrompu, horodatage ISO, et
`killing_the_process_mid_write_never_leaves_a_partial_batch` (processus réellement tué, 5 fois).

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

## Tests manuels de la V0.2 (sur le PC Windows)

| Test | Procédure | Statut |
| --- | --- | --- |
| Point de restauration | Ouvrir un monde, Sauvegardes → créer « A », renommer le monde, charger « A » | à faire |
| Corbeille | Après le test précédent, « Récupérer » l'état de la corbeille : le nom d'après revient | à faire |
| Vérification | Cliquer « Vérifier » sur un point : message « intacte » | à faire |
| Bac à sable | Créer un bac à sable, l'ouvrir depuis l'Accueil, le renommer, rouvrir le monde principal : inchangé | à faire |
| Ancien monde | Ouvrir le monde `Test.fws` créé en V0.1 : il passe en schéma v2 sans perte | à faire |

Limite : la coupure pendant une migration reste simulée dans le processus ; la coupure pendant l'écriture est réelle.

## Tests manuels de la V0.3 (sur le PC Windows)

| Test | Procédure | Statut |
| --- | --- | --- |
| Modèle vide | Import de données → choisir `Modele_Donnees_Mireva.xlsx` : 128 clubs, 0 erreur, 128 avertissements, monde officiel non disponible | à faire |
| Petit import | Remplir 3 noms de clubs dans une copie du modèle, ouvrir un monde de développement, importer : 128 clubs ajoutés, pyramide à jour à l'accueil | à faire |
| Conflit | Changer un nom dans le fichier et réimporter sans cocher « Remplacer » : le nom en place est conservé et signalé | à faire |
| Restauration | Sauvegardes → le point « Avant import … » existe et se charge | à faire |
