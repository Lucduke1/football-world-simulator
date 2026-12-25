# Passation

## État au 2026-12-25

- V0.1 écrite et testée sous Linux (22 tests ok, `cargo clippy` sans avertissement, `npm run build` ok,
  `cargo check -p fws-app` ok).
- Aucune opération inachevée.

## Prochaines actions

1. Sur le PC Windows : installer les prérequis (README), `cargo test`, `cargo tauri build`.
2. Installer, lancer, faire les tests manuels de `docs/TESTING.md`, prendre les captures aux 4 résolutions.
3. Rapporter les résultats réels ; corriger ; faire valider la V0.1 par l'utilisateur.
4. Puis V0.2 : contrats d'interface (calendrier, événements, règlements, historique), sauvegardes,
   points de restauration, corbeille 30 jours (D-23), bac à sable, empreinte d'intégrité.

## Commandes de reprise

```powershell
git log --oneline; git status
cargo test
cd ui; npm install; npm run build; cd ..
cd crates/fws-app; cargo tauri dev
```
