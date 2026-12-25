# Passation

## État au 2026-12-25

- V0.1 validée par l'utilisateur.
- V0.2 écrite et testée sous Linux (43 tests ok, clippy sans avertissement, `npm run build` ok, `npm audit` 0, `cargo check -p fws-app` ok).
- Livraison par bundle Git `fws-v0.2.bundle` (le dossier `.git` n'est pas inscriptible à distance).

## Prochaines actions

1. Sur le PC : `git pull .\fws-v0.2.bundle master`, `cd ui; npm.cmd install`, `cargo test`, `cargo tauri dev`.
2. Tests manuels de la V0.2 (`docs/TESTING.md`), puis validation.
3. V0.3 : import et validation des données (JSON, CSV, Excel), aperçu, rapport d'erreurs, transaction,
   provenance ; blocage du monde officiel tant que les divisions 1 à 4 ne sont pas complètes (D-28).

## Commandes de reprise

```powershell
git log --oneline; git status
cargo test
cd ui; npm.cmd install; npm.cmd run build; cd ..
cd crates\fws-app; cargo tauri dev
```
