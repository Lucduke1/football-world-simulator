# Passation

## État au 2026-12-25

- V0.1 et V0.2 validées par l'utilisateur.
- V0.3 écrite et testée sous Linux (73 tests ok, clippy sans avertissement, `npm run build` ok, `npm audit` 0, `cargo check -p fws-app` ok).
- Livraison par bundle Git `fws-v0.3.bundle`.
- Le classeur modèle de l'utilisateur est dans `data/official/Modele_Donnees_Mireva.xlsx` (vide : 128 identifiants, aucun nom).

## Prochaines actions

1. Sur le PC : `git pull .\fws-v0.3.bundle master`, `cd ui; npm.cmd install`, `cargo test`, `cargo tauri dev`.
2. Tests manuels de la V0.3 (`docs/TESTING.md`), puis validation.
3. Point ouvert : 30 ou 31 groupes (AMENDEMENTS.md).
4. V0.4 : génération des 384 clubs des divisions 5 à 9 (noms, villes, stades, capacités, identité temporaire) et pays étrangers
   simplifiés ; exige des décisions sur la génération (noms, villes, capacités) à proposer à l'utilisateur.

## Commandes de reprise

```powershell
git log --oneline; git status
cargo test
cargo run -p fws-cli -- import-preview data\official\Modele_Donnees_Mireva.xlsx
cd ui; npm.cmd install; npm.cmd run build; cd ..
cd crates\fws-app; cargo tauri dev
```
