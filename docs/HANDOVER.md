# Passation

## État au 2026-12-25 (V0.10.0)

Le jeu est jouable de bout en bout. La V0.10 est développée et testée sous Windows, en attente de validation par l'utilisateur.

### Où se trouve quoi (crates/fws-sim/src)
- `mandates.rs` fonctions et droits ; `cases.rs` enquêtes ; `debts.rs` dettes ; `intl.rs` sélections ; `foreign.rs` clubs fictifs ;
  `tactics.rs` dispositifs et profils ; `history.rs` carrière et mise à niveau des anciennes parties (`World::upgrade`, champ `version`).
- Commandes de l'application : `crates/fws-app/src/v10.rs`. Interface : `ui/src/features/game/V10.tsx`.
- Données tirées du classeur Osiris : `data/world/osiris.json` (budget, dette, tactique, philosophie, postes secondaires).
- Schéma v5 : table `player_season`. Un fichier v4 est migré à l'ouverture, l'original est gardé en `.avant-migration-v4`.

### Règle de compatibilité
Tout nouveau champ de `World`, `Club` ou `Player` porte `#[serde(default)]` ; compléter `upgrade()` et augmenter `VERSION`.

## Prochaines actions
1. Validation de la V0.10 par l'utilisateur, en particulier les hypothèses D-46 à D-52 (DECISIONS.md).
2. Voir KNOWN_ISSUES.md, section V0.10.

## Commandes de reprise
```powershell
git log --oneline; git status
cargo test --release
cd ui; npm.cmd install; npm.cmd run build; cd ..
cd crates\fws-app; cargo tauri dev
```
Test des parties V0.9 : définir FWS_OLD_SAVES sur un dossier contenant a.fws, b.fws et c.fws écrits par la V0.9.
