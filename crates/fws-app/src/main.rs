// Pas de console noire sous Windows en version publiée.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Couche « Commandes Tauri » : frontière de confiance entre l'interface et le noyau.
//! Toute entrée est validée ici ; l'interface ne contient aucune règle de jeu (§6).

use fws_core::Provenance;
use fws_store::saves::{Manifest, Saves, SnapshotKind};
use fws_store::{Store, WorldInfo};
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{Manager, State};

/// Un seul monde ouvert à la fois, un seul écrivain (§120).
struct AppState {
    world: Mutex<Option<Store>>,
    worlds_dir: PathBuf,
    sandboxes_dir: PathBuf,
    log_path: PathBuf,
}

fn log(state: &AppState, level: &str, msg: &str) {
    let at = fws_core::clock::iso_now();
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&state.log_path)
    {
        let _ = writeln!(f, "{at} [{level}] {msg}");
    }
}

type CmdResult<T> = Result<T, String>;

fn fail(state: &AppState, e: impl std::fmt::Display) -> String {
    let m = e.to_string();
    log(state, "ERREUR", &m);
    m
}

/// Dossier où vit un monde : les mondes de développement ou les bacs à sable (§98).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Folder {
    Worlds,
    Sandboxes,
}

impl AppState {
    fn folder(&self, f: Folder) -> &PathBuf {
        match f {
            Folder::Worlds => &self.worlds_dir,
            Folder::Sandboxes => &self.sandboxes_dir,
        }
    }
    /// Chemin d'un fichier de monde, limité aux deux dossiers de l'application (§125).
    fn world_file(&self, folder: Folder, file_name: &str) -> Result<PathBuf, String> {
        if file_name.contains(['/', '\\'])
            || file_name.contains("..")
            || !file_name.ends_with(".fws")
        {
            return Err(fail(self, "nom de fichier refusé"));
        }
        Ok(self.folder(folder).join(file_name))
    }
}

#[derive(Serialize)]
struct AppInfo {
    version: &'static str,
    worlds_dir: String,
    sandboxes_dir: String,
    log_path: String,
    world: Option<WorldInfo>,
}

#[derive(Serialize)]
struct WorldFile {
    file_name: String,
    folder: Folder,
}

#[tauri::command]
fn app_info(state: State<AppState>) -> CmdResult<AppInfo> {
    let world = state
        .world
        .lock()
        .unwrap()
        .as_ref()
        .map(|s| s.world())
        .transpose()
        .map_err(|e| fail(&state, e))?;
    Ok(AppInfo {
        version: env!("CARGO_PKG_VERSION"),
        worlds_dir: state.worlds_dir.display().to_string(),
        sandboxes_dir: state.sandboxes_dir.display().to_string(),
        log_path: state.log_path.display().to_string(),
        world,
    })
}

#[tauri::command]
fn list_worlds(state: State<AppState>) -> CmdResult<Vec<WorldFile>> {
    let mut out = vec![];
    for folder in [Folder::Worlds, Folder::Sandboxes] {
        for entry in std::fs::read_dir(state.folder(folder)).map_err(|e| fail(&state, e))? {
            let p = entry.map_err(|e| fail(&state, e))?.path();
            if p.is_file() && p.extension().and_then(|e| e.to_str()) == Some("fws") {
                out.push(WorldFile {
                    file_name: p.file_name().unwrap().to_string_lossy().into(),
                    folder,
                });
            }
        }
    }
    out.sort_by(|a, b| {
        (a.folder == Folder::Sandboxes, &a.file_name)
            .cmp(&(b.folder == Folder::Sandboxes, &b.file_name))
    });
    Ok(out)
}

/// Nom de fichier sûr : lettres, chiffres, - et _ ; rien d'autre (§125, chemins dangereux).
fn safe_file_stem(name: &str) -> Option<String> {
    let stem: String = name
        .trim()
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else if c == ' ' {
                '-'
            } else {
                '_'
            }
        })
        .collect();
    let stem = stem.trim_matches(|c| c == '-' || c == '_').to_string();
    if stem.is_empty() || stem.len() > 80 {
        None
    } else {
        Some(stem)
    }
}

/// Ouvre un monde : purge d'abord la corbeille de ses états de plus de 30 jours (D-23).
fn open_store(state: &AppState, path: &std::path::Path) -> Result<Store, String> {
    let store = Store::open(path).map_err(|e| fail(state, e))?;
    match Saves::for_world(path).purge_trash(fws_core::clock::unix_now()) {
        Ok(0) => {}
        Ok(n) => log(
            state,
            "INFO",
            &format!("corbeille : {n} état(s) de plus de 30 jours supprimé(s)"),
        ),
        Err(e) => log(state, "ERREUR", &format!("purge de la corbeille : {e}")),
    }
    Ok(store)
}

/// Crée un monde de développement. Le monde officiel n'est pas créable avant la V0.3 (§8, §121).
#[tauri::command]
fn create_world(state: State<AppState>, name: String, seed: u64) -> CmdResult<WorldInfo> {
    let stem = safe_file_stem(&name).ok_or_else(|| fail(&state, "nom de monde invalide"))?;
    let path = state.worlds_dir.join(format!("{stem}.fws"));
    if path.exists() {
        return Err(fail(
            &state,
            format!("un monde nommé « {stem} » existe déjà"),
        ));
    }
    let mut store = Store::open(&path).map_err(|e| fail(&state, e))?;
    let info = store
        .create_world(
            &format!("world-{seed:016x}"),
            &name,
            seed,
            Provenance::Synthetic,
        )
        .map_err(|e| fail(&state, e))?;
    log(
        &state,
        "INFO",
        &format!("monde créé : {} ({})", info.name, path.display()),
    );
    *state.world.lock().unwrap() = Some(store);
    Ok(info)
}

#[tauri::command]
fn open_world(state: State<AppState>, file_name: String, folder: Folder) -> CmdResult<WorldInfo> {
    let path = state.world_file(folder, &file_name)?;
    let mut guard = state.world.lock().unwrap();
    *guard = None; // ferme l'éventuel monde ouvert avant d'en ouvrir un autre
    let store = open_store(&state, &path)?;
    let info = store.world().map_err(|e| fail(&state, e))?;
    log(
        &state,
        "INFO",
        &format!("monde ouvert : {}", path.display()),
    );
    *guard = Some(store);
    Ok(info)
}

#[tauri::command]
fn close_world(state: State<AppState>) -> CmdResult<()> {
    *state.world.lock().unwrap() = None;
    log(&state, "INFO", "monde fermé");
    Ok(())
}

#[tauri::command]
fn rename_world(state: State<AppState>, new_name: String, role: String) -> CmdResult<WorldInfo> {
    let mut guard = state.world.lock().unwrap();
    let store = guard
        .as_mut()
        .ok_or_else(|| "aucun monde ouvert".to_string())?;
    store
        .rename_world(&new_name, &role)
        .map_err(|e| fail(&state, e))
}

#[tauri::command]
fn edit_log(state: State<AppState>) -> CmdResult<Vec<fws_store::EditEntry>> {
    let guard = state.world.lock().unwrap();
    let store = guard
        .as_ref()
        .ok_or_else(|| "aucun monde ouvert".to_string())?;
    store.edit_log().map_err(|e| fail(&state, e))
}

// ---------- Sauvegardes (V0.2) ----------

#[derive(Serialize)]
struct SavesOverview {
    folder: String,
    restore: Vec<Manifest>,
    auto: Vec<Manifest>,
    trash: Vec<Manifest>,
    trash_days: i64,
    autosaves_kept: usize,
}

fn with_open<T>(
    state: &AppState,
    f: impl FnOnce(&Store, Saves) -> fws_store::Result<T>,
) -> CmdResult<T> {
    let guard = state.world.lock().unwrap();
    let store = guard
        .as_ref()
        .ok_or_else(|| "aucun monde ouvert".to_string())?;
    let saves = Saves::for_world(store.path());
    f(store, saves).map_err(|e| fail(state, e))
}

#[tauri::command]
fn saves_overview(state: State<AppState>) -> CmdResult<SavesOverview> {
    with_open(&state, |_, saves| {
        Ok(SavesOverview {
            folder: saves.root().display().to_string(),
            restore: saves.list(SnapshotKind::Restore)?,
            auto: saves.list(SnapshotKind::Auto)?,
            trash: saves.list(SnapshotKind::Trash)?,
            trash_days: fws_store::saves::TRASH_DAYS,
            autosaves_kept: fws_store::saves::AUTOSAVES_KEPT,
        })
    })
}

#[tauri::command]
fn create_restore_point(state: State<AppState>, label: String) -> CmdResult<Manifest> {
    let label = label.trim().to_string();
    if label.is_empty() || label.chars().count() > 120 {
        return Err("le nom du point de restauration doit faire de 1 à 120 caractères".into());
    }
    let m = with_open(&state, |store, saves| {
        saves.snapshot(store, SnapshotKind::Restore, &label)
    })?;
    log(
        &state,
        "INFO",
        &format!("point de restauration créé : {} ({})", m.label, m.id),
    );
    Ok(m)
}

fn find(saves: &Saves, kind: SnapshotKind, id: &str) -> fws_store::Result<Manifest> {
    saves
        .list(kind)?
        .into_iter()
        .find(|m| m.id == id)
        .ok_or_else(|| fws_store::StoreError::Invalid(format!("sauvegarde introuvable : {id}")))
}

#[tauri::command]
fn verify_snapshot(state: State<AppState>, kind: SnapshotKind, id: String) -> CmdResult<()> {
    with_open(&state, |_, saves| {
        let m = find(&saves, kind, &id)?;
        saves.verify(&m)
    })
}

/// Charge un instantané. Le monde est fermé, l'état courant part dans la corbeille, puis le monde
/// restauré est rouvert. En cas d'échec, le monde d'origine est rouvert tel quel.
#[tauri::command]
fn load_snapshot(state: State<AppState>, kind: SnapshotKind, id: String) -> CmdResult<WorldInfo> {
    let mut guard = state.world.lock().unwrap();
    let path = guard
        .as_ref()
        .ok_or_else(|| "aucun monde ouvert".to_string())?
        .path()
        .to_path_buf();
    *guard = None;
    let saves = Saves::for_world(&path);
    let result = find(&saves, kind, &id).and_then(|m| saves.restore(&m).map(|t| (m, t)));
    let store = open_store(&state, &path)?;
    let info = store.world().map_err(|e| fail(&state, e))?;
    *guard = Some(store);
    match result {
        Ok((m, trashed)) => {
            log(
                &state,
                "INFO",
                &format!(
                    "sauvegarde chargée : {} ; état précédent en corbeille : {}",
                    m.id, trashed.id
                ),
            );
            Ok(info)
        }
        Err(e) => Err(fail(
            &state,
            format!("chargement refusé, le monde n'a pas été modifié : {e}"),
        )),
    }
}

#[tauri::command]
fn create_sandbox(state: State<AppState>, name: String) -> CmdResult<String> {
    let stem = safe_file_stem(&name).ok_or_else(|| fail(&state, "nom de bac à sable invalide"))?;
    let path = with_open(&state, |store, _| {
        Saves::create_sandbox(store, &state.sandboxes_dir, &stem)
    })?;
    log(
        &state,
        "INFO",
        &format!("bac à sable créé : {}", path.display()),
    );
    Ok(format!("{stem}.fws"))
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let data = app.path().app_data_dir()?;
            let worlds_dir = data.join("Mondes");
            let sandboxes_dir = data.join("Bacs a sable");
            let log_dir = app.path().app_log_dir()?;
            for d in [&worlds_dir, &sandboxes_dir, &log_dir] {
                std::fs::create_dir_all(d)?;
            }
            let state = AppState {
                world: Mutex::new(None),
                worlds_dir,
                sandboxes_dir,
                log_path: log_dir.join("journal-technique.log"),
            };
            log(
                &state,
                "INFO",
                &format!("démarrage v{}", env!("CARGO_PKG_VERSION")),
            );
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            app_info,
            list_worlds,
            create_world,
            open_world,
            close_world,
            rename_world,
            edit_log,
            saves_overview,
            create_restore_point,
            verify_snapshot,
            load_snapshot,
            create_sandbox
        ])
        .run(tauri::generate_context!())
        .expect("échec du démarrage de l'application");
}
