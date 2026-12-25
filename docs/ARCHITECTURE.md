# Architecture

Référence complète : audit de conception, section « Architecture » (https://claude.ai/artifact/BsNnvS7PVo3o6u6XzSBbtK).

## Couches (dépendances à sens unique)

| Couche | Crate / dossier | Rôle | État V0.1 |
| --- | --- | --- | --- |
| Interface | `ui/` (React, TypeScript, Vite) | Affiche et envoie des commandes ; aucune règle de jeu | Navigation, accueil, paramètres |
| Commandes | `crates/fws-app` (Tauri 2) | Frontière de confiance, validation, permissions minimales | 17 commandes |
| Orchestrateur | `crates/fws-sim` | Charge, exécute le moteur, écrit en transaction, reprise | V0.15 (avec la progression du temps) |
| Moteur | `crates/fws-engine` | Simulation pure, sans I/O | V0.7 et suivantes |
| Persistance | `crates/fws-store` | SQLite WAL, un écrivain, migrations sur copie, sauvegardes vérifiées | Fait (schéma v2) |
| Règlements | `crates/fws-rules` | Pyramide, montées, descentes, barrages, classement comparatif, en données | Fait (pyramide) |
| Import | `crates/fws-import` | Lecture, correspondance, analyse ; n'écrit rien | Fait |
| Déterminisme | `crates/fws-rng` | Flux pseudo-aléatoires nommés | Fait |
| Socle | `crates/fws-core` | Dates de monde, monnaie, provenance, contrats d'interface | Fait |
| Banc d'essai | `crates/fws-cli` (binaire `fws`) | Même noyau, sans interface | Fait |

## Règles

- Un fichier `.fws` = un monde = une base SQLite.
- Un seul écrivain : toute écriture est une transaction `IMMEDIATE` ; un second écrivain reçoit `Busy`.
- Le jour 0 du monde est le 2027-07-01 ; les calculs se font en jours entiers, sans limite de durée.
- Montants en centimes d'euro entiers (`Money(i64)`).
- L'interface ne peut ouvrir que des fichiers du dossier des mondes ; les noms de fichier sont assainis.
- Permissions Tauri : `core:default` seulement ; aucun accès réseau, shell ou système de fichiers exposé.
- CSP stricte : aucune ressource externe.
