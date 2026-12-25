# Journal des versions

## 0.1.0 — 2026-12-25 (développée, testée sous Linux ; non encore livrée sous Windows)

- Socle : dates de monde (jour 0 = 2027-07-01), monnaie en centimes d'euro, provenance des mondes.
- Générateur pseudo-aléatoire reproductible à flux nommés, valeurs de référence figées.
- Persistance SQLite (WAL, un écrivain), migration v1, migrations sur copie vérifiée, refus des pertes.
- Journal des actions et flux d'événements en ajout seul, idempotent.
- Banc d'essai `fws` (rng-check, new-world, info, rename, log, migrate, check).
- Application Tauri 2 : fenêtre, icône, configuration de l'installateur NSIS, permissions minimales, journal technique.
- Interface : thème sombre, barre latérale, barre supérieure (monde, date, rôle), accueil fonctionnel, paramètres ;
  les autres pages annoncent la version qui les remplira.
