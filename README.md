# Football World Simulator

Simulation et gestion d'un univers footballistique complet, à partir du 1er juillet 2027.
Application de bureau Windows, entièrement hors ligne.

**État : version 0.3 (socle, sauvegardes, pyramide et import de données).** Aucune règle de jeu n'est encore présente : voir `docs/ROADMAP.md`.

## Prérequis sous Windows

| Outil | Version | Installation |
| --- | --- | --- |
| Rust (MSVC) | 1.80 ou plus | https://rustup.rs puis `rustup default stable-msvc` |
| Outils de compilation C++ | Visual Studio Build Tools 2022, charge « Développement Desktop en C++ » | https://visualstudio.microsoft.com/fr/visual-cpp-build-tools/ |
| Node.js | 20 ou plus | https://nodejs.org |
| WebView2 | déjà présent sur Windows 10 et 11 | — |
| Tauri CLI | 2.x | `cargo install tauri-cli --version "^2" --locked` |

## Commandes

Depuis le dossier du projet, dans PowerShell :

```powershell
cd ui; npm.cmd install; cd ..   # npm.cmd : contourne le blocage des scripts PowerShell

cargo test                                   # tests du noyau (73 tests en V0.3)
cargo run -p fws-cli --release -- rng-check  # banc d'essai : reproductibilité
cargo run -p fws-cli -- pyramid               # pyramide officielle
cargo run -p fws-cli -- import-preview data\official\Modele_Donnees_Mireva.xlsx

cd crates/fws-app
cargo tauri dev                              # application en mode développement
cargo tauri build                            # installateur : target/release/bundle/nsis/
```

## Où sont les données

- Mondes : `%APPDATA%\fr.genestet.footballworldsimulator\Mondes\*.fws` (sauvegardes dans `<nom>.saves\`)
- Bacs à sable : `%APPDATA%\fr.genestet.footballworldsimulator\Bacs a sable\*.fws`
- Journal technique : `%LOCALAPPDATA%\fr.genestet.footballworldsimulator\logs\journal-technique.log`

Ces dossiers sont hors du dossier d'installation : une mise à jour ou une désinstallation ne les touche pas.

## Documents

`CLAUDE.md` (consignes de reprise) · `docs/SPECIFICATIONS.md` (cahier des charges V1.1, source unique) ·
`docs/ARCHITECTURE.md` · `docs/DECISIONS.md` · `docs/DATABASE.md` · `docs/ROADMAP.md` · `docs/PROGRESS.md` ·
`docs/AMENDEMENTS.md` · `docs/DOSSIER_PYRAMIDE_MIREVA.md` · `docs/TESTING.md` · `docs/PERFORMANCE.md` · `docs/KNOWN_ISSUES.md` · `docs/CHANGELOG.md` · `docs/HANDOVER.md`

## Recevoir une nouvelle version

Chaque version arrive sous forme d'un fichier `fws-vX.Y.bundle` dans le dossier du projet :

```powershell
git pull .\fws-vX.Y.bundle master
cd ui; npm.cmd install; cd ..
```
