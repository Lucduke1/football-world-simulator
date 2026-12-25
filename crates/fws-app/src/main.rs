// Pas de console noire sous Windows en version publiée.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Couche « Commandes Tauri » : frontière de confiance entre l'interface et le noyau.
//! Toute entrée est validée ici ; l'interface ne contient aucune règle de jeu (§6).

use fws_core::Provenance;
use fws_store::{Store, WorldInfo};
use serde::Serialize;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{Manager, State};

/// Un seul monde ouvert à la fois, un seul écrivain (§120).
struct AppState {
    world: Mutex<Option<Store>>,
    worlds_dir: PathBuf,
    log_path: PathBuf,
}

fn log(state: &AppState, level: &str, msg: &str) {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&state.log_path)
    {
        let _ = writeln!(f, "unix:{secs} [{level}] {msg}");
    }
}

#[derive(Serialize)]
struct AppInfo {
    version: &'static str,
    worlds_dir: String,
    log_path: String,
    world: Option<WorldInfo>,
}

#[derive(Serialize)]
struct WorldFile {
    file_name: String,
    path: String,
}

type CmdResult<T> = Result<T, String>;

fn fail(state: &AppState, e: impl std::fmt::Display) -> String {
    let m = e.to_string();
    log(state, "ERREUR", &m);
    m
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
        log_path: state.log_path.display().to_string(),
        world,
    })
}

#[tauri::command]
fn list_worlds(state: State<AppState>) -> CmdResult<Vec<WorldFile>> {
    let mut out = vec![];
    for entry in std::fs::read_dir(&state.worlds_dir).map_err(|e| fail(&state, e))? {
        let p = entry.map_err(|e| fail(&state, e))?.path();
        if p.extension().and_then(|e| e.to_str()) == Some("fws") {
            out.push(WorldFile {
                file_name: p.file_name().unwrap().to_string_lossy().into(),
                path: p.display().to_string(),
            });
        }
    }
    out.sort_by(|a, b| a.file_name.cmp(&b.file_name));
    Ok(out)
}

/// Nom de fichier sûr : lettres, chiffres, espaces, - et _ ; rien d'autre (§125, chemins dangereux).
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
fn open_world(state: State<AppState>, file_name: String) -> CmdResult<WorldInfo> {
    // Seuls les fichiers du dossier des mondes sont ouvrables depuis l'interface.
    if file_name.contains(['/', '\\']) || !file_name.ends_with(".fws") {
        return Err(fail(&state, "nom de fichier refusé"));
    }
    let path = state.worlds_dir.join(&file_name);
    let store = Store::open(&path).map_err(|e| fail(&state, e))?;
    let info = store.world().map_err(|e| fail(&state, e))?;
    log(
        &state,
        "INFO",
        &format!("monde ouvert : {}", path.display()),
    );
    *state.world.lock().unwrap() = Some(store);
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

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let data = app.path().app_data_dir()?;
            let worlds_dir = data.join("Mondes");
            let log_dir = app.path().app_log_dir()?;
            std::fs::create_dir_all(&worlds_dir)?;
            std::fs::create_dir_all(&log_dir)?;
            let state = AppState {
                world: Mutex::new(None),
                worlds_dir,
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
            edit_log
        ])
        .run(tauri::generate_context!())
        .expect("échec du démarrage de l'application");
}
