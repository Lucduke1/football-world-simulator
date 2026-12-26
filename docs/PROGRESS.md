# Avancement

États : développé → testé → livré → validé (définitions dans l'audit, section « Critères d'acceptation »).

| Version | État | Détail |
| --- | --- | --- |
| V0.1 | validée par l'utilisateur le 2026-12-25 | Tests et application vérifiés sous Windows (capture 1920×1080). Non faits à la validation : installateur, lancement hors ligne, désinstallation, captures 1280×720, 2560×1440, 3840×2160 |
| V0.2 | validée par l'utilisateur le 2026-12-25 | Montée de schéma, bac à sable, points de restauration et corbeille vérifiés sous Windows |
| V0.3 | testée (Linux) | 73 tests automatiques passés, clippy sans avertissement, application compilée sous Linux ; à vérifier sous Windows |
| V0.4 à V0.9 | livrées | Voir CHANGELOG.md, KNOWN_ISSUES.md et l'historique Git |
| V0.10 | testée sous Windows | Tests automatiques et essai piloté de l'application sur une saison complète ; à valider par l'utilisateur |
| V0.11 | testée sous Windows | Modes PRO et PLAYER, optimisations ; à valider par l'utilisateur |
| V0.12 | testée sous Windows | Base King's League intégrée, demandes de NEXT_UPDATE.md ; à valider par l'utilisateur |
| V0.13 | testée sous Windows | Équilibrage Europe et King's League, suspensions, blessures, contrats, recrutement européen ; à valider |

## Fonctionnalités V0.2

| Fonctionnalité | État |
| --- | --- |
| Contrats d'interface (événements, calendrier, règlements, corrections) | testé |
| Schéma v2 et montée des fichiers v1 | testé |
| Points de restauration, corbeille 30 jours, bac à sable | testé (noyau), interface vérifiée en aperçu navigateur |
| Sauvegardes automatiques | fonction testée ; déclenchement branché en V0.15 avec la progression du temps |
| Coupure réelle pendant l'écriture | testé (Linux) |
| Écran Sauvegardes | compilé, aperçu navigateur vérifié, non lancé sous Windows |

## Fonctionnalités V0.3

| Fonctionnalité | État |
| --- | --- |
| Pyramide 512 clubs et règles du dossier | testé |
| Passage de saison (structure) sur 74 saisons | testé |
| Lecture Excel, CSV, texte, JSON | testé (dont le modèle de l'utilisateur) |
| Correspondance des colonnes | testé |
| Rapport d'analyse | testé |
| Import transactionnel, conflits, point de restauration | testé |
| Création du monde officiel bloquée si incomplet | testé |
| Écran Import | compilé, aperçu navigateur vérifié, non lancé sous Windows |

## V0.4 — livrée (monde jouable). Tests : 78 réussis, 0 échec. Application vérifiée en vrai (Linux, écran virtuel) : création du monde officiel, saison complète (9 031 matchs), validation MFA, saison 2, revue 2D.
