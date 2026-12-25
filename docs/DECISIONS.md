# Décisions

Registre complet des 34 décisions : audit de conception, section « Registre des décisions ».

## Décisions de l'utilisateur (2026-12-25)

| ID | Décision |
| --- | --- |
| D-01 | Positions 2D régénérées depuis la graine ; seuls les événements notables et les statistiques sont stockés |
| D-07 | Niveaux 7 à 9 étanches : ni montée ni descente entre le niveau 6 et le niveau 7 |
| D-09 | GEN calculé depuis les attributs avec pondération par poste ; une édition EFL réajuste les attributs et marque le joueur « édité » |
| D-19 | Monnaie : euro, stocké en centimes entiers |
| D-21 | Fortune des propriétaires illimitée mais chaque injection tracée ; indicateur d'équilibre |
| D-23 | Corbeille de 30 jours pour l'état quitté lors d'un chargement de point de restauration |
| D-28 | Données officielles exigées pour les divisions 1 à 4 ; divisions 5 à 9 générées et marquées |
| D-32 | Archives : tout est conservé, sans limite de durée ni réduction de détail |
| D-33 | Corrections historiques : MFA seule, tracées (ancienne valeur visible, raison obligatoire), recalcul des agrégats concernés |
| D-31 | PC de référence : Ryzen 5 7600X, 32 Go DDR5 6000, SSD NVMe ; budgets à fixer après mesures |

Ouvertes : D-02 à D-06, D-08, D-10 à D-18, D-20, D-22, D-24 à D-27, D-29, D-30, D-34.

## Décisions techniques locales (réversibles, documentées)

| Date | Décision | Raison |
| --- | --- | --- |
| 2026-12-25 | Générateur : FNV-1a 64 + SplitMix64 + xoshiro256**, écrits dans le projet, sans dépendance | Aucune mise à jour de bibliothèque ne peut changer les résultats (§118) |
| 2026-12-25 | Premier gel des valeurs de référence du générateur (`frozen_reference_values`) | Détecter tout changement d'algorithme ; ne jamais les modifier pour faire passer un test |
| 2026-12-25 | Migration sur copie vérifiée ; l'original est conservé en `.avant-migration-vN` | §120 |
| 2026-12-25 | Un retour de schéma qui ferait perdre des données est refusé | §100 : pas de perte silencieuse |
| 2026-12-25 | Le monde officiel n'est pas créable avant l'import validé (V0.3) | §8, §121 |
| 2026-12-25 | `fws-app` exclu des `default-members` Cargo | Les tests du noyau tournent partout sans dépendances graphiques |
| 2026-12-25 | Installateur NSIS par utilisateur, WebView2 embarqué en amorçage | Installation sans droits administrateur |
| 2026-12-25 | 5 sauvegardes automatiques conservées | Le cahier n'en fixe pas le nombre ; réglable plus tard |
| 2026-12-25 | Sauvegardes dans `<monde>.saves/{auto,restore,trash}`, une copie SQLite + un manifeste JSON avec SHA-256 | Vérification d'intégrité sans ouvrir le monde (§120) |
| 2026-12-25 | La corbeille est purgée à l'ouverture d'un monde, sur l'horloge réelle | D-23 ; le moteur n'utilise jamais l'horloge réelle |
| 2026-12-25 | Charger une sauvegarde d'une autre provenance (ex. bac à sable vers monde principal) est refusé | §98 |
| 2026-12-25 | Priorité par défaut des événements : 100 ; les valeurs par type seront fixées avec leurs modules | §119 |
| 2026-12-25 | Vite 8 et @vitejs/plugin-react 6 | Corrige les vulnérabilités signalées par `npm audit` (outils de développement uniquement) |
