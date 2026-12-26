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

mod v10;

/// Un seul monde ouvert à la fois, un seul écrivain (§120).
struct AppState {
    world: Mutex<Option<Store>>,
    worlds_dir: PathBuf,
    sandboxes_dir: PathBuf,
    staging_dir: PathBuf,
    log_path: PathBuf,
    /// Fichier de données reçu et analysé, en attente de confirmation (V0.3).
    staged: Mutex<Option<Staged>>,
    /// Monde simulé en mémoire, enregistré après chaque avancée du temps (V0.4).
    sim: std::sync::Arc<Mutex<Option<fws_sim::World>>>,
    cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

struct Staged {
    token: String,
    path: PathBuf,
    source: fws_import::SourceFile,
    mappings: Vec<Option<fws_import::ColumnMapping>>,
    analysis: fws_import::Analysis,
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
    /// Nom du monde lu dans le fichier (sans migration) ; `None` si illisible.
    world_name: Option<String>,
    provenance: Option<String>,
    /// Partie commencée : saison, date, dernière sauvegarde (UTC) et clubs contrôlés.
    season: Option<i32>,
    date: Option<String>,
    saved_at: Option<String>,
    clubs: Vec<String>,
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
                let raw = Store::open_raw(&p).ok();
                let info = raw.as_ref().and_then(|s| s.world().ok());
                let sum = raw.as_ref().and_then(|s| s.save_summary());
                out.push(WorldFile {
                    season: sum.as_ref().map(|x| x.0),
                    date: sum.as_ref().map(|x| fws_core::WorldDay(x.1).to_civil().to_string()),
                    saved_at: sum.as_ref().map(|x| x.2.clone()),
                    clubs: sum.map(|x| x.3).unwrap_or_default(),
                    file_name: p.file_name().unwrap().to_string_lossy().into(),
                    folder,
                    world_name: info.as_ref().map(|w| w.name.clone()),
                    provenance: info.map(|w| w.provenance),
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
/// « Supprime » une partie : le fichier est déplacé dans le dossier Corbeille (jamais détruit, D-23).
#[tauri::command]
fn delete_world(state: State<AppState>, file_name: String, folder: Folder) -> CmdResult<String> {
    let name = std::path::Path::new(&file_name).file_name().and_then(|n| n.to_str()).ok_or("nom invalide")?.to_string();
    let src = state.folder(folder).join(&name);
    if !src.is_file() || src.extension().and_then(|e| e.to_str()) != Some("fws") {
        return Err("partie introuvable".into());
    }
    {
        let mut g = state.world.lock().unwrap();
        if g.as_ref().is_some_and(|s| s.path() == src.as_path()) {
            *g = None;
            *state.sim.lock().unwrap() = None;
        }
    }
    let bin = state.worlds_dir.join("Corbeille");
    std::fs::create_dir_all(&bin).map_err(|e| fail(&state, e))?;
    let dst = bin.join(format!("{}.{}.fws", name.trim_end_matches(".fws"), fws_core::clock::unix_now()));
    std::fs::rename(&src, &dst).map_err(|e| fail(&state, e))?;
    for ext in ["fws-wal", "fws-shm"] {
        let side = src.with_extension(ext);
        if side.exists() { let _ = std::fs::remove_file(side); }
    }
    log(&state, "INFO", &format!("partie déplacée à la corbeille : {}", dst.display()));
    Ok(format!("Partie déplacée dans {}.", dst.display()))
}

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
    *state.sim.lock().unwrap() = None;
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
    *state.sim.lock().unwrap() = None;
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
    *state.sim.lock().unwrap() = None;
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

// ---------- Import (V0.3) ----------

#[derive(Serialize)]
struct SheetPreview {
    name: String,
    header_row: usize,
    headers: Vec<String>,
    sample: Vec<(usize, Vec<String>)>,
    rows: usize,
    mapping: Option<fws_import::ColumnMapping>,
}

#[derive(Serialize)]
struct FieldInfo {
    key: &'static str,
    label: &'static str,
    required: bool,
}

#[derive(Serialize)]
struct ImportPreview {
    token: String,
    file_name: String,
    sheets: Vec<SheetPreview>,
    report: fws_import::Report,
    counts: std::collections::BTreeMap<String, usize>,
    /// Ce qui manque pour créer le monde officiel ; vide = possible.
    official_problems: Vec<String>,
    fields: std::collections::BTreeMap<String, Vec<FieldInfo>>,
}

fn preview_of(st: &Staged) -> ImportPreview {
    let mut counts = std::collections::BTreeMap::new();
    counts.insert("club".into(), st.analysis.clubs.len());
    counts.insert("player".into(), st.analysis.players.len());
    counts.insert("stadium".into(), st.analysis.stadiums.len());
    counts.insert("staff".into(), st.analysis.staff.len());
    let fields = fws_import::Entity::ALL
        .iter()
        .map(|e| {
            let k = serde_json::to_value(e)
                .unwrap()
                .as_str()
                .unwrap()
                .to_string();
            (
                k,
                e.fields()
                    .iter()
                    .map(|f| FieldInfo {
                        key: f.key,
                        label: f.label,
                        required: f.required,
                    })
                    .collect(),
            )
        })
        .collect();
    ImportPreview {
        token: st.token.clone(),
        file_name: st.source.file_name.clone(),
        sheets: st
            .source
            .sheets
            .iter()
            .zip(&st.mappings)
            .map(|(s, m)| SheetPreview {
                name: s.name.clone(),
                header_row: s.header_row,
                headers: s.headers.clone(),
                sample: s.rows.iter().take(5).cloned().collect(),
                rows: s.rows.len(),
                mapping: m.clone(),
            })
            .collect(),
        report: st.analysis.report.clone(),
        counts,
        official_problems: fws_store::official_readiness_from(
            &st.analysis.clubs,
            &fws_rules::official_pyramid(),
        ),
        fields,
    }
}

fn known_clubs(state: &AppState) -> std::collections::BTreeSet<String> {
    state
        .world
        .lock()
        .unwrap()
        .as_ref()
        .and_then(|s| s.club_ids().ok())
        .unwrap_or_default()
}

/// Reçoit le contenu d'un fichier choisi dans l'interface (aucun accès disque donné à l'interface),
/// le dépose dans le dossier d'attente et l'analyse. Rien n'est écrit dans le monde.
#[tauri::command]
fn import_preview(
    state: State<AppState>,
    file_name: String,
    bytes: Vec<u8>,
) -> CmdResult<ImportPreview> {
    if bytes.len() > 20 * 1024 * 1024 {
        return Err(fail(&state, "fichier de plus de 20 Mo refusé"));
    }
    let safe: String = file_name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || ".-_ ".contains(c) {
                c
            } else {
                '_'
            }
        })
        .collect();
    let token = format!("{}", fws_core::clock::unix_now());
    let dir = state.staging_dir.join(&token);
    std::fs::create_dir_all(&dir).map_err(|e| fail(&state, e))?;
    let path = dir.join(&safe);
    std::fs::write(&path, &bytes).map_err(|e| fail(&state, e))?;
    let mut source = fws_import::read_file(&path).map_err(|e| fail(&state, e))?;
    source.file_name = file_name;
    let mappings: Vec<_> = source.sheets.iter().map(fws_import::propose).collect();
    let analysis = fws_import::analyse(
        &source,
        &mappings,
        &fws_rules::official_pyramid(),
        &known_clubs(&state),
    );
    log(
        &state,
        "INFO",
        &format!(
            "analyse d'import : {} ({} erreur(s), {} avertissement(s))",
            source.file_name,
            analysis.report.errors(),
            analysis.report.warnings()
        ),
    );
    let st = Staged {
        token,
        path,
        source,
        mappings,
        analysis,
    };
    let preview = preview_of(&st);
    *state.staged.lock().unwrap() = Some(st);
    Ok(preview)
}

/// Relance l'analyse avec la correspondance corrigée par l'utilisateur.
#[tauri::command]
fn import_remap(
    state: State<AppState>,
    token: String,
    mappings: Vec<Option<fws_import::ColumnMapping>>,
) -> CmdResult<ImportPreview> {
    let known = known_clubs(&state);
    let mut guard = state.staged.lock().unwrap();
    let st = guard
        .as_mut()
        .filter(|s| s.token == token)
        .ok_or_else(|| "analyse expirée : rechoisissez le fichier".to_string())?;
    if mappings.len() != st.source.sheets.len() {
        return Err("correspondance incomplète".into());
    }
    for (m, s) in mappings.iter().zip(&st.source.sheets) {
        if let Some(m) = m {
            let valid: Vec<&str> = m.entity.fields().iter().map(|f| f.key).collect();
            if m.columns.len() != s.headers.len()
                || m.columns
                    .iter()
                    .flatten()
                    .any(|k| !valid.contains(&k.as_str()))
            {
                return Err(format!(
                    "correspondance invalide pour la feuille « {} »",
                    s.name
                ));
            }
        }
    }
    st.mappings = mappings;
    st.analysis = fws_import::analyse(
        &st.source,
        &st.mappings,
        &fws_rules::official_pyramid(),
        &known,
    );
    Ok(preview_of(st))
}

/// Importe l'analyse confirmée dans le monde ouvert.
#[tauri::command]
fn import_apply(
    state: State<AppState>,
    token: String,
    overwrite: bool,
    role: String,
) -> CmdResult<fws_store::ImportOutcome> {
    let staged = state.staged.lock().unwrap();
    let st = staged
        .as_ref()
        .filter(|s| s.token == token)
        .ok_or_else(|| "analyse expirée : rechoisissez le fichier".to_string())?;
    let mut guard = state.world.lock().unwrap();
    let store = guard
        .as_mut()
        .ok_or_else(|| "aucun monde ouvert".to_string())?;
    let out = store
        .import_with_safety(
            &st.analysis,
            &st.path,
            &fws_store::ImportOptions { role, overwrite },
        )
        .map_err(|e| fail(&state, e))?;
    log(
        &state,
        "INFO",
        &format!(
            "import {} : {:?}, {} conflit(s)",
            st.source.file_name,
            out.inserted,
            out.conflicts.len()
        ),
    );
    Ok(out)
}

/// Crée le monde officiel, si et seulement si les divisions 1 à 4 sont complètes et nommées.
#[tauri::command]
fn create_official_world(
    state: State<AppState>,
    token: String,
    name: String,
    seed: u64,
) -> CmdResult<WorldInfo> {
    let stem = safe_file_stem(&name).ok_or_else(|| fail(&state, "nom de monde invalide"))?;
    let path = state.worlds_dir.join(format!("{stem}.fws"));
    if path.exists() {
        return Err(fail(&state, format!("une partie nommée « {stem} » existe déjà : choisissez un autre nom")));
    }
    let staged = state.staged.lock().unwrap();
    let st = staged
        .as_ref()
        .filter(|s| s.token == token)
        .ok_or_else(|| "analyse expirée : rechoisissez le fichier".to_string())?;
    let mut guard = state.world.lock().unwrap();
    *guard = None;
    let store = Store::create_official_world(
        &path,
        &name,
        seed,
        &st.analysis,
        &st.path,
        &fws_rules::official_pyramid(),
    )
    .map_err(|e| fail(&state, e))?;
    let info = store.world().map_err(|e| fail(&state, e))?;
    log(
        &state,
        "INFO",
        &format!("monde officiel créé : {} ({})", info.name, path.display()),
    );
    *guard = Some(store);
    Ok(info)
}

#[tauri::command]
fn group_fill(state: State<AppState>) -> CmdResult<Vec<fws_store::GroupFill>> {
    let guard = state.world.lock().unwrap();
    let store = guard
        .as_ref()
        .ok_or_else(|| "aucun monde ouvert".to_string())?;
    store.group_fill().map_err(|e| fail(&state, e))
}

// ---------- Monde simulé (V0.4) ----------

fn load_sim(state: &AppState) {
    let w = state
        .world
        .lock()
        .unwrap()
        .as_ref()
        .and_then(|s| s.load_world().ok().flatten());
    *state.sim.lock().unwrap() = w;
}

fn with_sim<T>(state: &AppState, f: impl FnOnce(&fws_sim::World) -> T) -> CmdResult<T> {
    let g = state.sim.lock().unwrap();
    let w = g
        .as_ref()
        .ok_or("la simulation de ce monde n'a pas commencé")?;
    Ok(f(w))
}

fn persist(state: &AppState, w: &mut fws_sim::World, autosave: bool) -> CmdResult<()> {
    let mut g = state.world.lock().unwrap();
    let store = g.as_mut().ok_or("aucun monde ouvert")?;
    store.save_world(w).map_err(|e| fail(state, e))?;
    if autosave {
        Saves::for_world(store.path())
            .autosave(store)
            .map_err(|e| fail(state, e))?;
    }
    Ok(())
}

fn money(c: i64) -> String {
    fws_core::Money(c).to_string()
}

#[derive(Serialize)]
struct SimStatus {
    started: bool,
    date: String,
    season: i32,
    pending: Vec<fws_sim::world::PendingDecision>,
    notes: Vec<String>,
    controlled: Vec<(String, String)>,
    mandates: Vec<serde_json::Value>,
    divisions: Vec<(String, String, Vec<String>)>,
}

#[tauri::command]
fn sim_status(state: State<AppState>) -> CmdResult<SimStatus> {
    if state.sim.lock().unwrap().is_none() {
        load_sim(&state);
    }
    let g = state.sim.lock().unwrap();
    Ok(match g.as_ref() {
        Some(w) => SimStatus {
            started: true,
            date: w.date(),
            season: w.season,
            pending: w.pending.clone(),
            notes: w.notes.clone(),
            controlled: w
                .clubs
                .iter()
                .filter(|c| c.controlled && c.kind == 0)
                .map(|c| (c.uid.clone(), c.name.clone()))
                .collect(),
            mandates: v10::status_mandates(w),
            divisions: w
                .pyramid
                .divisions
                .iter()
                .map(|d| {
                    (
                        d.id.clone(),
                        d.name.clone(),
                        d.groups.iter().map(|g| g.letter.clone()).collect(),
                    )
                })
                .collect(),
        },
        None => SimStatus {
            started: false,
            date: String::new(),
            season: 0,
            pending: vec![],
            notes: vec![],
            controlled: vec![],
            mandates: vec![],
            divisions: vec![],
        },
    })
}

#[tauri::command]
fn sim_start(state: State<AppState>, kings: bool) -> CmdResult<()> {
    let w = {
        let mut g = state.world.lock().unwrap();
        let store = g.as_mut().ok_or("aucun monde ouvert")?;
        store.start_simulation_with(kings).map_err(|e| fail(&state, e))?
    };
    log(
        &state,
        "INFO",
        &format!(
            "simulation démarrée : {} clubs, {} joueurs",
            w.clubs.len(),
            w.players.len()
        ),
    );
    *state.sim.lock().unwrap() = Some(w);
    Ok(())
}

/// Avance le temps hors du fil d'interface ; `days` = 0 pour aller jusqu'à la fin de la saison.
#[tauri::command]
async fn sim_advance(state: State<'_, AppState>, days: i64, club_uid: Option<String>) -> CmdResult<fws_sim::AdvanceReport> {
    state
        .cancel
        .store(false, std::sync::atomic::Ordering::Relaxed);
    let sim = state.sim.clone();
    let cancel = state.cancel.clone();
    let mut w = sim
        .lock()
        .unwrap()
        .take()
        .ok_or("la simulation de ce monde n'a pas commencé")?;
    let (w, rep) = tauri::async_runtime::spawn_blocking(move || {
        let next = club_uid.as_ref().and_then(|u| w.clubs.iter().position(|c| &c.uid == u)).and_then(|c| w.next_match_day(c));
        let target = match (club_uid.is_some(), next) {
            (true, Some(d)) => d,
            (true, None) => w.day,
            _ if days <= 0 => i64::MAX,
            _ => w.day + days,
        };
        let rep = w.advance_to(target, &cancel);
        (w, rep)
    })
    .await
    .map_err(|e| e.to_string())?;
    let mut w = w;
    let r = persist(&state, &mut w, true);
    *sim.lock().unwrap() = Some(w);
    r?;
    log(
        &state,
        "INFO",
        &format!(
            "temps avancé : {} jour(s), {} match(s), {}",
            rep.days, rep.matches, rep.stopped
        ),
    );
    Ok(rep)
}

#[tauri::command]
fn sim_cancel(state: State<AppState>) {
    state
        .cancel
        .store(true, std::sync::atomic::Ordering::Relaxed);
}

#[derive(Serialize)]
struct ClubRow {
    uid: String,
    name: String,
    division: String,
    division_id: String,
    group: String,
    city: String,
    reputation: u8,
    balance: String,
    balance_cents: i64,
    controlled: bool,
    generated: bool,
    squad: usize,
    avg_gen: u8,
}

fn club_row(w: &fws_sim::World, c: usize) -> ClubRow {
    club_row_with(w, c, &w.squad(c))
}

/// Même ligne avec l'effectif déjà connu : les listes parcourent les joueurs une seule fois.
fn club_row_with(w: &fws_sim::World, c: usize, sq: &[usize]) -> ClubRow {
    let avg = if sq.is_empty() {
        0
    } else {
        (sq.iter().map(|&p| w.players[p].gen() as u32).sum::<u32>() / sq.len() as u32) as u8
    };
    let cl = &w.clubs[c];
    ClubRow {
        uid: cl.uid.clone(),
        name: cl.name.clone(),
        division: w.division_name(&cl.division),
        division_id: cl.division.clone(),
        group: cl.group.clone(),
        city: cl.city.clone(),
        reputation: cl.reputation,
        balance: money(cl.balance),
        balance_cents: cl.balance,
        controlled: cl.controlled,
        generated: cl.provenance == fws_sim::Provenance::Generated,
        squad: sq.len(),
        avg_gen: avg,
    }
}

#[derive(Serialize)]
struct StandingOut {
    pos: usize,
    club: ClubRow,
    played: u16,
    won: u16,
    drawn: u16,
    lost: u16,
    gf: u16,
    ga: u16,
    points: i32,
}

#[tauri::command]
fn standings(
    state: State<AppState>,
    division: String,
    group: String,
) -> CmdResult<Vec<StandingOut>> {
    with_sim(&state, |w| {
        let sq = w.squads();
        w.standings(&division, &group)
            .into_iter()
            .enumerate()
            .map(|(i, r)| StandingOut {
                pos: i + 1,
                club: club_row_with(w, r.club, &sq[r.club]),
                played: r.played,
                won: r.won,
                drawn: r.drawn,
                lost: r.lost,
                gf: r.gf,
                ga: r.ga,
                points: r.points,
            })
            .collect()
    })
}

#[derive(Serialize)]
struct FixtureOut {
    season: i32,
    id: u32,
    date: String,
    day: i64,
    competition: String,
    home: String,
    away: String,
    home_uid: String,
    away_uid: String,
    score: Option<String>,
}

#[tauri::command]
fn fixtures(
    state: State<AppState>,
    from_day: i64,
    to_day: i64,
    club_uid: Option<String>,
    limit: usize,
    playoffs: Option<bool>,
) -> CmdResult<Vec<FixtureOut>> {
    with_sim(&state, |w| {
        let club = club_uid.and_then(|u| w.clubs.iter().position(|c| c.uid == u));
        let po = playoffs.unwrap_or(false);
        let mut v: Vec<&fws_sim::Fixture> = w
            .fixtures
            .iter()
            .filter(|f| {
                f.day >= from_day
                    && f.day <= to_day
                    && club.is_none_or(|c| f.home == c || f.away == c)
                    && (!po || matches!(f.comp, fws_sim::Competition::Playoff { .. }))
            })
            .collect();
        v.sort_by_key(|f| (f.day, f.id));
        v.truncate(limit.max(1));
        v.into_iter()
            .map(|f| FixtureOut {
                season: w.season,
                id: f.id,
                date: fws_core::WorldDay(f.day).to_civil().to_string(),
                day: f.day,
                competition: f.comp.label(&|d| w.division_name(d)),
                home: w.clubs[f.home].name.clone(),
                away: w.clubs[f.away].name.clone(),
                home_uid: w.clubs[f.home].uid.clone(),
                away_uid: w.clubs[f.away].uid.clone(),
                score: f.result.as_ref().map(|r| {
                    let mut s = format!("{}-{}", r.hg, r.ag);
                    if r.extra_time {
                        s.push_str(" ap");
                    }
                    if let Some((a, b)) = r.pens {
                        s.push_str(&format!(" ({a}-{b} tab)"));
                    }
                    s
                }),
            })
            .collect()
    })
}

#[derive(Serialize)]
struct MatchDetail {
    fixture: FixtureOut,
    result: serde_json::Value,
    names: std::collections::BTreeMap<usize, String>,
    uids: std::collections::BTreeMap<usize, String>,
}

#[tauri::command]
fn match_detail(state: State<AppState>, season: i32, id: u32) -> CmdResult<MatchDetail> {
    let json = {
        let g = state.world.lock().unwrap();
        g.as_ref()
            .ok_or("aucun monde ouvert")?
            .match_result_json(season, id)
            .map_err(|e| fail(&state, e))?
            .ok_or("match non encore joué")?
    };
    with_sim(&state, |w| {
        let result: serde_json::Value = serde_json::from_str(&json).unwrap_or_default();
        let mut names = std::collections::BTreeMap::new();
        if let Some(evs) = result.get("events").and_then(|e| e.as_array()) {
            for e in evs {
                for k in ["player", "other"] {
                    if let Some(p) = e.get(k).and_then(|x| x.as_u64()) {
                        names.insert(
                            p as usize,
                            w.players
                                .get(p as usize)
                                .map(|p| p.name.clone())
                                .unwrap_or_default(),
                        );
                    }
                }
            }
        }
        for p in result.get("lineups").and_then(|l| l.as_array()).into_iter().flatten().filter_map(|s| s.as_array()).flatten() {
            if let Some(p) = p.get(0).and_then(|x| x.as_u64()) {
                names.insert(p as usize, w.players.get(p as usize).map(|p| p.name.clone()).unwrap_or_default());
            }
        }
        let f = w.fixtures.iter().find(|f| f.id == id);
        let fixture = match f {
            Some(f) => FixtureOut {
                season,
                id,
                date: fws_core::WorldDay(f.day).to_civil().to_string(),
                day: f.day,
                competition: f.comp.label(&|d| w.division_name(d)),
                home: w.clubs[f.home].name.clone(),
                away: w.clubs[f.away].name.clone(),
                home_uid: w.clubs[f.home].uid.clone(),
                away_uid: w.clubs[f.away].uid.clone(),
                score: None,
            },
            None => FixtureOut {
                season,
                id,
                date: String::new(),
                day: 0,
                competition: "Saison archivée".into(),
                home: String::new(),
                away: String::new(),
                home_uid: String::new(),
                away_uid: String::new(),
                score: None,
            },
        };
        MatchDetail {
            fixture,
            result,
            uids: names.keys().filter_map(|&p| w.players.get(p).map(|x| (p, x.uid.clone()))).collect(),
            names,
        }
    })
}

#[derive(Serialize)]
struct PlayerOut {
    uid: String,
    name: String,
    age: i32,
    nationality: String,
    pos: String,
    profile: String,
    alt: Vec<String>,
    gen: u8,
    potential: u8,
    attrs: [u8; 6],
    club: Option<String>,
    club_uid: Option<String>,
    value: String,
    wage: String,
    contract_end: i32,
    form: i8,
    morale: i8,
    fatigue: u8,
    injured: bool,
    suspended: u8,
    apps: u16,
    goals: u16,
    assists: u16,
    rating: f32,
    career_apps: u32,
    career_goals: u32,
    generated: bool,
    edited: bool,
    retired: bool,
}

fn player_out(w: &fws_sim::World, p: usize) -> PlayerOut {
    let pl = &w.players[p];
    let day = fws_core::WorldDay(w.day);
    PlayerOut {
        uid: pl.uid.clone(),
        name: pl.name.clone(),
        age: pl.age(day),
        nationality: pl.nationality.clone(),
        pos: pl.pos.label().into(),
        profile: pl.profile.clone(),
        alt: pl.alt.iter().map(|x| x.label().into()).collect(),
        gen: pl.gen(),
        potential: pl.potential,
        attrs: pl.attrs,
        club: pl.club.map(|c| w.clubs[c].name.clone()),
        club_uid: pl.club.map(|c| w.clubs[c].uid.clone()),
        value: money(w.market_value(p)),
        wage: money(pl.wage),
        contract_end: pl.contract_end_year,
        form: pl.form,
        morale: pl.morale,
        fatigue: pl.fatigue,
        injured: pl.injured_until > w.day,
        suspended: pl.suspended,
        apps: pl.stats.apps,
        goals: pl.stats.goals,
        assists: pl.stats.assists,
        rating: if pl.stats.apps > 0 {
            pl.stats.rating_sum as f32 / pl.stats.apps as f32 / 10.0
        } else {
            0.0
        },
        career_apps: pl.career_apps,
        career_goals: pl.career_goals,
        generated: pl.provenance == fws_sim::Provenance::Generated,
        edited: pl.edited,
        retired: pl.retired,
    }
}

#[derive(Serialize)]
struct Page<T> {
    total: usize,
    items: Vec<T>,
}

#[tauri::command]
fn players_search(
    state: State<AppState>,
    query: String,
    pos: Option<String>,
    sort: String,
    offset: usize,
    limit: usize,
    free_only: bool,
) -> CmdResult<Page<PlayerOut>> {
    with_sim(&state, |w| {
        let q = fws_rules::pyramid::normalize(&query);
        // Nom de club comparé une fois par club, pas une fois par joueur.
        let club_ok: Vec<bool> = w.clubs.iter().map(|c| !q.is_empty() && fws_rules::pyramid::normalize(&c.name).contains(&q)).collect();
        let idx: Vec<usize> = (0..w.players.len())
            .filter(|&p| {
                let pl = &w.players[p];
                !pl.retired
                    && pos
                        .as_deref()
                        .is_none_or(|x| x.is_empty() || pl.pos.label() == x)
                    && (!free_only || pl.club.is_none())
                    && (q.is_empty()
                        || pl.club.is_some_and(|c| club_ok[c])
                        || fws_rules::pyramid::normalize(&pl.name).contains(&q))
            })
            .collect();
        let key = |p: usize| -> i32 {
            let pl = &w.players[p];
            match sort.as_str() {
                "goals" => -(pl.stats.goals as i32),
                "potential" => -(pl.potential as i32),
                "age" => pl.age(fws_core::WorldDay(w.day)),
                _ => -(pl.gen() as i32),
            }
        };
        let mut keyed: Vec<(i32, usize)> = idx.into_iter().map(|p| (key(p), p)).collect();
        keyed.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| w.players[a.1].uid.cmp(&w.players[b.1].uid)));
        let idx: Vec<usize> = keyed.into_iter().map(|(_, p)| p).collect();
        Page {
            total: idx.len(),
            items: idx
                .into_iter()
                .skip(offset)
                .take(limit.clamp(1, 200))
                .map(|p| player_out(w, p))
                .collect(),
        }
    })
}

#[derive(Serialize)]
struct ClubDetail {
    club: ClubRow,
    stadium: String,
    capacity: u32,
    colors: String,
    coach: String,
    coach_quality: u8,
    points_penalty: i32,
    formation: String,
    squad: Vec<PlayerOut>,
    ledger: Vec<fws_store::sim::LedgerRow>,
    totals: Vec<(String, String)>,
}

#[tauri::command]
fn clubs_list(state: State<AppState>, query: String) -> CmdResult<Vec<ClubRow>> {
    with_sim(&state, |w| {
        let q = fws_rules::pyramid::normalize(&query);
        let mut v: Vec<usize> = (0..w.clubs.len())
            .filter(|&c| w.clubs[c].country == "MIR")
            .filter(|&c| {
                q.is_empty()
                    || fws_rules::pyramid::normalize(&w.clubs[c].name).contains(&q)
                    || fws_rules::pyramid::normalize(&w.clubs[c].city).contains(&q)
            })
            .collect();
        v.sort_by_key(|&c| {
            (
                w.level(c),
                w.clubs[c].group.clone(),
                w.clubs[c].name.clone(),
            )
        });
        let sq = w.squads();
        v.into_iter().map(|c| club_row_with(w, c, &sq[c])).collect()
    })
}

#[tauri::command]
fn club_detail(state: State<AppState>, uid: String) -> CmdResult<ClubDetail> {
    let (ledger, totals) = {
        let g = state.world.lock().unwrap();
        let s = g.as_ref().ok_or("aucun monde ouvert")?;
        (
            s.ledger_for(&uid, 60).map_err(|e| fail(&state, e))?,
            s.ledger_totals(&uid).map_err(|e| fail(&state, e))?,
        )
    };
    with_sim(&state, |w| {
        let c = w
            .clubs
            .iter()
            .position(|c| c.uid == uid)
            .ok_or("club inconnu")?;
        let mut sq = w.squad(c);
        sq.sort_by_key(|&p| {
            (
                w.players[p].pos.line(),
                std::cmp::Reverse(w.players[p].gen()),
            )
        });
        let cl = &w.clubs[c];
        Ok(ClubDetail {
            club: club_row(w, c),
            stadium: cl.stadium.clone(),
            capacity: cl.capacity,
            colors: cl.colors.clone(),
            formation: cl.formation.clone(),
            coach: cl.coach.name.clone(),
            coach_quality: cl.coach.quality,
            points_penalty: cl.points_penalty,
            squad: sq.into_iter().map(|p| player_out(w, p)).collect(),
            ledger,
            totals: totals.into_iter().map(|(k, v)| (k, money(v))).collect(),
        })
    })?
}

fn mutate<T>(
    state: &AppState,
    f: impl FnOnce(&mut fws_sim::World) -> Result<T, String>,
) -> CmdResult<T> {
    let mut g = state.sim.lock().unwrap();
    let w = g
        .as_mut()
        .ok_or("la simulation de ce monde n'a pas commencé")?;
    let out = f(w)?;
    let mut w2 = std::mem::replace(w, w.clone());
    drop(g);
    persist(state, &mut w2, false)?;
    *state.sim.lock().unwrap() = Some(w2);
    Ok(out)
}

fn player_idx(w: &fws_sim::World, uid: &str) -> Result<usize, String> {
    w.players
        .iter()
        .position(|p| p.uid == uid)
        .ok_or_else(|| "joueur inconnu".into())
}
fn club_idx(w: &fws_sim::World, uid: &str) -> Result<usize, String> {
    w.clubs
        .iter()
        .position(|c| c.uid == uid)
        .ok_or_else(|| "club inconnu".into())
}

#[tauri::command]
fn transfer_offer(
    state: State<AppState>,
    player_uid: String,
    club_uid: String,
    fee_euros: i64,
) -> CmdResult<String> {
    mutate(&state, |w| {
        let p = player_idx(w, &player_uid)?;
        let c = club_idx(w, &club_uid)?;
        w.need(c, &["president", "sporting_director"])?;
        w.offer(p, c, fee_euros * 100)
    })
}

#[tauri::command]
fn transfer_loan(state: State<AppState>, player_uid: String, club_uid: String) -> CmdResult<()> {
    mutate(&state, |w| {
        let p = player_idx(w, &player_uid)?;
        let c = club_idx(w, &club_uid)?;
        let owner = w.players[p].club.ok_or("joueur sans club")?;
        w.need(owner, &["president", "sporting_director"])?;
        w.loan(p, c)
    })
}

#[tauri::command]
fn set_formation(state: State<AppState>, club_uid: String, formation: String) -> CmdResult<()> {
    mutate(&state, |w| {
        let c = club_idx(w, &club_uid)?;
        w.need(c, &["president", "coach", "national_coach"])?;
        w.set_formation(c, &formation)
    })
}

#[tauri::command]
fn contract_renew(state: State<AppState>, player_uid: String, years: i32, wage_euros: i64) -> CmdResult<String> {
    mutate(&state, |w| {
        let p = player_idx(w, &player_uid)?;
        w.need(w.players[p].club.ok_or("joueur sans club")?, &["president", "sporting_director"])?;
        w.renew(p, years, wage_euros * 100)
    })
}

#[tauri::command]
fn contract_release(state: State<AppState>, player_uid: String) -> CmdResult<String> {
    mutate(&state, |w| {
        let p = player_idx(w, &player_uid)?;
        w.need(w.players[p].club.ok_or("joueur sans club")?, &["president", "sporting_director"])?;
        w.release(p)
    })
}

#[tauri::command]
fn records(state: State<AppState>) -> CmdResult<serde_json::Value> {
    with_sim(&state, |w| {
        let (top, hof) = w.records();
        let uid = |n: &str, g: u32, a: u32| w.players.iter().find(|p| p.name == n && p.career_goals == g && p.career_apps == a).map(|p| p.uid.clone());
        let top: Vec<_> = top.into_iter().map(|t| { let u = uid(&t.0, t.2, t.3); (t.0, t.1, t.2, t.3, t.4, u) }).collect();
        let hof: Vec<_> = hof.into_iter().map(|t| { let u = uid(&t.0, t.2, t.3); (t.0, t.1, t.2, t.3, u) }).collect();
        serde_json::json!({ "scorers": top, "hall_of_fame": hof })
    })
}

#[tauri::command]
fn owner_inject(state: State<AppState>, club_uid: String, euros: i64) -> CmdResult<()> {
    mutate(&state, |w| {
        let c = club_idx(w, &club_uid)?;
        w.need(c, &["president"])?;
        w.inject(c, euros * 100)
    })
}

#[tauri::command]
fn mfa_validate(state: State<AppState>, role: String, swaps: Vec<(String, String)>) -> CmdResult<()> {
    need_mfa(&state, &role)?;
    mutate(&state, |w| w.validate_promotions(&swaps))
}

/// Le rôle affiché doit être celui de la MFA **et** la personne doit réellement tenir ce mandat.
fn need_mfa(state: &AppState, role: &str) -> Result<(), String> {
    if role != "mfa" {
        return Err("décision réservée au Directeur de la MFA : changez de responsabilité active".into());
    }
    with_sim(state, |w| w.need_role("mfa"))?
}

#[tauri::command]
fn mfa_movements(state: State<AppState>) -> CmdResult<Vec<fws_sim::mfa::MoveView>> {
    with_sim(&state, |w| w.movement_views())
}

#[tauri::command]
fn projection(state: State<AppState>) -> CmdResult<Vec<(String, String)>> {
    with_sim(&state, |w| w.projection().into_iter().map(|(a, b)| (a, b.to_string())).collect())
}

#[tauri::command]
fn set_control(state: State<AppState>, club_uid: String, on: bool) -> CmdResult<()> {
    mutate(&state, |w| {
        let c = club_idx(w, &club_uid)?;
        if w.clubs[c].kind != 0 || w.clubs[c].country != "MIR" {
            return Err("seuls les clubs de Miréva peuvent être rachetés".into());
        }
        w.set_control(c, on);
        Ok(())
    })
}

#[tauri::command]
fn mfa_licence(state: State<AppState>, role: String, club_uid: String, ok: bool, reason: String) -> CmdResult<()> {
    need_mfa(&state, &role)?;
    mutate(&state, |w| {
        let c = club_idx(w, &club_uid)?;
        w.set_licence(c, ok, &reason);
        Ok(())
    })
}

#[tauri::command]
fn mfa_postpone(state: State<AppState>, role: String, fixture_id: u32, day: i64) -> CmdResult<String> {
    need_mfa(&state, &role)?;
    mutate(&state, |w| w.postpone(fixture_id, day))
}

#[tauri::command]
fn mfa_merge(state: State<AppState>, role: String, a: String, b: String, name: String) -> CmdResult<String> {
    need_mfa(&state, &role)?;
    mutate(&state, |w| {
        let (a, b) = (club_idx(w, &a)?, club_idx(w, &b)?);
        w.merge(a, b, &name)
    })
}

#[tauri::command]
fn mfa_create(state: State<AppState>, role: String, slot: String, name: String, city: String, stadium: String, colors: String) -> CmdResult<String> {
    need_mfa(&state, &role)?;
    mutate(&state, |w| {
        let c = club_idx(w, &slot)?;
        w.create_club(c, &name, &city, &stadium, &colors)
    })
}

#[tauri::command]
fn mfa_quota(state: State<AppState>, role: String, division: String, n: u8) -> CmdResult<()> {
    need_mfa(&state, &role)?;
    mutate(&state, |w| w.set_euro_quota(&division, n))
}

#[tauri::command]
fn mfa_investigate(state: State<AppState>, role: String, club_uid: String, subject: String) -> CmdResult<u32> {
    need_mfa(&state, &role)?;
    mutate(&state, |w| {
        let c = club_idx(w, &club_uid)?;
        w.open_investigation(c, &subject)
    })
}

#[tauri::command]
fn mfa_close(state: State<AppState>, role: String, id: u32, outcome: String, points: i32, fine_euros: i64, ban_days: i64) -> CmdResult<()> {
    need_mfa(&state, &role)?;
    mutate(&state, |w| w.close_investigation(id, &outcome, points, fine_euros * 100, ban_days))
}

fn season_of(day: i64) -> i32 {
    let d = fws_core::WorldDay(day).to_civil();
    if d.month >= 7 { d.year } else { d.year - 1 }
}

fn fin_group(kind: &str, amount: i64) -> (&'static str, &'static str) {
    // (sens, catégorie) ; sens « R » = revenu, « D » = dépense.
    let side = if amount >= 0 { "R" } else { "D" };
    let cat = match (kind, amount >= 0) {
        ("droits_tv", _) => "Droits télévisés",
        ("billetterie", _) => "Billetterie",
        ("abonnements", _) => "Abonnements",
        ("sponsors", _) => "Sponsoring et partenariats",
        ("merchandising", _) => "Partenariats : produits dérivés",
        ("transferts", true) => "Vente de joueurs",
        ("transferts", false) => "Indemnités de transfert",
        ("primes", true) | ("primes_europe", true) => "Primes sportives",
        ("salaires", _) => "Salaires des joueurs",
        ("staff", _) => "Salaires du staff",
        ("primes_joueurs", _) => "Primes et bonus",
        ("interets_dette", _) => "Intérêts de la dette",
        ("remboursement_dette", _) => "Remboursement de la dette",
        ("infrastructures", _) => "Entretien des infrastructures",
        (_, true) => "Autres revenus",
        _ => "Autres dépenses",
    };
    (side, cat)
}

#[tauri::command]
fn finance_state(state: State<AppState>, club_uid: String) -> CmdResult<serde_json::Value> {
    let rows = {
        let g = state.world.lock().unwrap();
        let s = g.as_ref().ok_or("aucun monde ouvert")?;
        s.ledger_for(&club_uid, 40000).map_err(|e| fail(&state, e))?
    };
    with_sim(&state, |w| {
        let Ok(c) = club_idx(w, &club_uid) else { return serde_json::json!(null) };
        let cur = season_of(w.day);
        let mut by_cat: std::collections::BTreeMap<(String, String), i64> = Default::default();
        let mut seasons: std::collections::BTreeMap<i32, (i64, i64)> = Default::default();
        for r in &rows {
            if r.kind == "solde_initial" || r.kind == "injection" { continue; } // capital, pas un revenu
            let (side, cat) = fin_group(&r.kind, r.amount);
            let sn = season_of(r.day);
            let e = seasons.entry(sn).or_default();
            if r.amount >= 0 { e.0 += r.amount } else { e.1 += -r.amount }
            if sn == cur {
                *by_cat.entry((side.into(), cat.into())).or_default() += r.amount.abs();
            }
        }
        let cat_list = |s: &str| by_cat.iter().filter(|((a, _), _)| a == s).map(|((_, c), v)| serde_json::json!({"cat": c, "cents": v})).collect::<Vec<_>>();
        let rev: i64 = by_cat.iter().filter(|((a, _), _)| a == "R").map(|(_, v)| *v).sum();
        let exp: i64 = by_cat.iter().filter(|((a, _), _)| a == "D").map(|(_, v)| *v).sum();
        let payroll_week: i64 = w.squad(c).iter().map(|&p| w.players[p].wage).sum();
        // Évolution : solde à la fin de chaque mois (reconstitué depuis le journal, le plus récent d'abord).
        let mut bal = w.clubs[c].balance;
        let mut evo: Vec<(String, i64)> = vec![];
        let mut last = String::new();
        for r in &rows {
            let m = r.date[..7].to_string();
            if m != last {
                evo.push((m.clone(), bal));
                last = m;
            }
            bal -= r.amount;
        }
        evo.reverse();
        let tx: Vec<_> = rows.iter().take(300).map(|r| serde_json::json!({"date": r.date, "kind": fin_group(&r.kind, r.amount).1, "cents": r.amount, "label": r.label})).collect();
        serde_json::json!({
            "club": w.clubs[c].name, "season": cur, "balance": w.clubs[c].balance,
            "transfer_budget": (w.clubs[c].balance / 4).max(0), "available": w.clubs[c].balance.max(0),
            "payroll_week": payroll_week, "payroll_year": payroll_week * 52,
            "revenue": rev, "expense": exp, "result": rev - exp,
            "revenues": cat_list("R"), "expenses": cat_list("D"),
            "seasons": seasons.iter().map(|(s, (r, d))| serde_json::json!({"season": s, "revenue": r, "expense": d, "result": r - d})).collect::<Vec<_>>(),
            "evolution": evo.iter().rev().take(24).rev().map(|(m, b)| serde_json::json!({"month": m, "balance": b})).collect::<Vec<_>>(),
            "transactions": tx,
        })
    })
}

#[tauri::command]
fn lineup_state(state: State<AppState>, club_uid: String) -> CmdResult<serde_json::Value> {
    with_sim(&state, |w| {
        let c = club_idx(w, &club_uid).unwrap_or(0);
        let day = w.day;
        let squad: Vec<_> = w.squad(c).iter().map(|&p| {
            let pl = &w.players[p];
            let fit: serde_json::Map<String, serde_json::Value> = fws_sim::Pos::ALL.iter().map(|s| (s.label().to_string(), serde_json::json!((pl.fit(*s) * 100.0).round()))).collect();
            serde_json::json!({ "uid": pl.uid, "name": pl.name, "pos": pl.pos.label(), "gen": pl.gen(), "potential": pl.potential,
                "alt": pl.alt.iter().map(|s| s.label()).collect::<Vec<_>>(), "profile": pl.profile,
                "form": pl.form, "fatigue": pl.fatigue, "injured": pl.injured_until > day, "suspended": pl.suspended > 0, "fit": fit,
                "apps": pl.stats.apps, "goals": pl.stats.goals })
        }).collect();
        let club = &w.clubs[c];
        let current = club.lineups.get(club.active_lineup).cloned().unwrap_or_else(|| w.auto_lineup(c, &club.formation));
        serde_json::json!({ "club": club.name, "controlled": club.controlled, "can": w.can(c, &["president", "coach", "national_coach"]), "coach": club.coach.name, "philosophy": club.philosophy, "formations": fws_sim::FORMATIONS,
            "layout": fws_sim::FORMATIONS.iter().map(|f| { let t = fws_sim::tactics::get(f); (f.to_string(), serde_json::json!({ "style": t.style, "mods": [t.mods.0, t.mods.1, t.mods.2], "slots": t.slots.iter().map(|s| serde_json::json!({ "x": s.x, "y": s.y, "role": s.role })).collect::<Vec<_>>() })) }).collect::<std::collections::BTreeMap<_,_>>(),
            "slots": fws_sim::FORMATIONS.iter().map(|f| (f.to_string(), fws_sim::lineup::formation_slots(f).iter().map(|p| p.label()).collect::<Vec<_>>())).collect::<std::collections::BTreeMap<_,_>>(),
            "squad": squad, "saved": club.lineups.iter().map(|l| l.name.clone()).collect::<Vec<_>>(),
            "active": club.lineups.get(club.active_lineup).map(|l| l.name.clone()), "current": current })
    })
}

#[tauri::command]
fn lineup_auto(state: State<AppState>, club_uid: String, formation: String) -> CmdResult<fws_sim::Lineup> {
    with_sim(&state, |w| { let c = club_idx(w, &club_uid).unwrap_or(0); w.auto_lineup(c, &formation) })
}

#[tauri::command]
fn lineup_save(state: State<AppState>, role: String, club_uid: String, lineup: serde_json::Value) -> CmdResult<String> {
    let _ = role;
    let l: fws_sim::Lineup = serde_json::from_value(lineup).map_err(|e| format!("composition illisible : {e}"))?;
    mutate(&state, |w| { let c = club_idx(w, &club_uid)?; w.need(c, &["president", "coach", "national_coach"])?; w.save_lineup(c, l) })
}

#[tauri::command]
fn lineup_activate(state: State<AppState>, club_uid: String, name: String) -> CmdResult<()> {
    mutate(&state, |w| { let c = club_idx(w, &club_uid)?; w.need(c, &["president", "coach", "national_coach"])?; w.activate_lineup(c, &name) })
}

#[tauri::command]
fn lineup_delete(state: State<AppState>, club_uid: String, name: String) -> CmdResult<()> {
    mutate(&state, |w| { let c = club_idx(w, &club_uid)?; w.need(c, &["president", "coach", "national_coach"])?; w.delete_lineup(c, &name) })
}

fn need_roles(role: &str, ok: &[&str]) -> Result<(), String> {
    if ok.contains(&role) { Ok(()) } else { Err(format!("action non autorisée pour ce rôle ({role})")) }
}
/// Une négociation n'est ouverte qu'aux dirigeants du club concerné.
fn need_deal(w: &fws_sim::World, id: u32) -> Result<(), String> {
    let me = w.deals.iter().find(|d| d.id == id).ok_or("négociation inconnue")?.me;
    w.need(me, &CLUB_ROLES)
}
const CLUB_ROLES: [&str; 2] = ["president", "sporting_director"];

fn deal_json(w: &fws_sim::World, d: &fws_sim::deals::Deal) -> serde_json::Value {
    let p = &w.players[d.player];
    let other = d.other.map(|c| w.clubs[c].name.clone());
    serde_json::json!({
        "id": d.id, "selling": d.selling, "stage": d.stage, "me": w.clubs[d.me].name, "me_uid": w.clubs[d.me].uid,
        "other": other, "other_uid": d.other.map(|c| w.clubs[c].uid.clone()),
        "player": { "uid": p.uid, "name": p.name, "age": p.age(fws_core::WorldDay(w.day)), "pos": p.pos.label(), "gen": p.gen(), "potential": p.potential,
            "value": w.market_value(d.player), "wage": p.wage, "contract_end": p.contract_end_year, "club": p.club.map(|c| w.clubs[c].name.clone()) },
        "fee": d.fee, "bonus": d.bonus, "sell_on": d.sell_on, "swap": d.swap.map(|s| w.players[s].name.clone()), "swap_uid": d.swap.map(|s| w.players[s].uid.clone()),
        "ask": if d.selling { serde_json::Value::Null } else { serde_json::json!(d.ask) },
        "wage": d.wage, "years": d.years, "signing": d.signing, "perf_bonus": d.perf_bonus,
        "want_wage": d.want_wage, "suggested_wage": w.negotiated_wage(d.player, d.me, d.years.max(3)),
        "rounds": d.rounds, "balance": w.clubs[d.me].balance,
        "history": d.history.iter().map(|h| serde_json::json!({ "date": fws_core::WorldDay(h.day).to_civil().to_string(), "who": h.who, "text": h.text })).collect::<Vec<_>>(),
    })
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct MarketFilter {
    query: String, pos: String, status: String, sort: String,
    age_min: i32, age_max: i32, gen_min: u8, gen_max: u8, pot_min: u8, value_max_eur: i64, level: u8, limit: usize,
}

#[tauri::command]
fn market_search(state: State<AppState>, club_uid: String, filter: MarketFilter) -> CmdResult<serde_json::Value> {
    with_sim(&state, |w| {
        let me = club_idx(w, &club_uid).ok();
        let q = fws_rules::pyramid::normalize(&filter.query);
        let day = fws_core::WorldDay(w.day);
        let squads = w.squads();
        let status = |p: usize| w.market_status_ranked(p, |c| squads[c].iter().filter(|&&x| x != p && w.players[x].gen() > w.players[p].gen()).count());
        let mut v: Vec<usize> = (0..w.players.len()).filter(|&p| {
            let pl = &w.players[p];
            if pl.team != 0 || pl.retired || pl.club == me { return false; }
            if let Some(c) = pl.club { if w.clubs[c].country != "MIR" { return false; } }
            let age = pl.age(day);
            (q.is_empty() || fws_rules::pyramid::normalize(&pl.name).contains(&q))
                && (filter.pos.is_empty() || pl.pos.label() == filter.pos)
                && (filter.age_min == 0 || age >= filter.age_min) && (filter.age_max == 0 || age <= filter.age_max)
                && pl.gen() >= filter.gen_min && (filter.gen_max == 0 || pl.gen() <= filter.gen_max) && pl.potential >= filter.pot_min
                && (filter.value_max_eur == 0 || w.market_value(p) <= filter.value_max_eur * 100)
                && (filter.level == 0 || pl.club.is_some_and(|c| w.level(c) == filter.level))
                && (filter.status.is_empty() || filter.status == "tous" || status(p) == filter.status)
        }).collect();
        match filter.sort.as_str() {
            "valeur" => v.sort_by_key(|&p| (std::cmp::Reverse(w.market_value(p)), p)),
            "potentiel" => v.sort_by_key(|&p| (std::cmp::Reverse(w.players[p].potential), p)),
            "age" => v.sort_by_key(|&p| (w.players[p].age(day), p)),
            _ => v.sort_by_key(|&p| (std::cmp::Reverse(w.players[p].gen()), p)),
        }
        let total = v.len();
        v.truncate(if filter.limit == 0 { 60 } else { filter.limit.min(200) });
        let rows: Vec<_> = v.into_iter().map(|p| {
            let pl = &w.players[p];
            let interest: Vec<String> = w.interested_among(p, &squads).into_iter().map(|c| w.clubs[c].name.clone()).collect();
            serde_json::json!({ "uid": pl.uid, "name": pl.name, "age": pl.age(day), "pos": pl.pos.label(), "gen": pl.gen(), "potential": pl.potential,
                "value": w.market_value(p), "ask": me.map(|m| w.asking_for(p, m)).unwrap_or(0), "wage": pl.wage, "contract_end": pl.contract_end_year,
                "club": pl.club.map(|c| w.clubs[c].name.clone()), "division": pl.club.map(|c| w.division_name(&w.clubs[c].division)),
                "status": status(p), "interest": interest })
        }).collect();
        serde_json::json!({ "total": total, "rows": rows })
    })
}

#[tauri::command]
fn deal_open(state: State<AppState>, role: String, club_uid: String, player_uid: String) -> CmdResult<u32> {
    need_roles(&role, &CLUB_ROLES)?;
    mutate(&state, |w| { let c = club_idx(w, &club_uid)?; let p = player_idx(w, &player_uid)?; w.need(c, &CLUB_ROLES)?; w.open_buy(c, p) })
}

#[tauri::command]
fn deal_state(state: State<AppState>, id: u32) -> CmdResult<serde_json::Value> {
    with_sim(&state, |w| w.deals.iter().find(|d| d.id == id).map(|d| deal_json(w, d)).unwrap_or(serde_json::Value::Null))
}

#[tauri::command]
fn deals_list(state: State<AppState>, club_uid: String) -> CmdResult<serde_json::Value> {
    with_sim(&state, |w| {
        let c = club_idx(w, &club_uid).unwrap_or(0);
        let mut v: Vec<_> = w.deals.iter().filter(|d| d.me == c).collect();
        v.sort_by_key(|d| std::cmp::Reverse(d.id));
        let listed: Vec<_> = w.listed.iter().filter(|(p, _)| w.players[*p].club == Some(c)).map(|(p, a)| serde_json::json!({ "uid": w.players[*p].uid, "name": w.players[*p].name, "ask": a })).collect();
        serde_json::json!({ "deals": v.into_iter().take(60).map(|d| {
            let j = deal_json(w, d);
            serde_json::json!({ "id": d.id, "selling": d.selling, "stage": d.stage, "player": w.players[d.player].name, "other": j["other"], "fee": d.fee, "date": fws_core::WorldDay(d.opened).to_civil().to_string() })
        }).collect::<Vec<_>>(), "listed": listed })
    })
}

#[tauri::command]
fn deal_offer(state: State<AppState>, role: String, id: u32, fee_eur: i64, bonus_eur: i64, sell_on: u8, swap_uid: Option<String>) -> CmdResult<String> {
    need_roles(&role, &CLUB_ROLES)?;
    mutate(&state, |w| {
        let swap = match swap_uid.filter(|s| !s.is_empty()) { Some(u) => Some(player_idx(w, &u)?), None => None };
        need_deal(w, id)?;
        w.deal_offer(id, fee_eur * 100, bonus_eur * 100, sell_on, swap)
    })
}

#[tauri::command]
fn deal_contract(state: State<AppState>, role: String, id: u32, wage_eur: i64, years: i32, signing_eur: i64, perf_eur: i64) -> CmdResult<String> {
    need_roles(&role, &CLUB_ROLES)?;
    mutate(&state, |w| { need_deal(w, id)?; w.deal_contract(id, wage_eur * 100, years, signing_eur * 100, perf_eur * 100) })
}

#[tauri::command]
fn deal_cancel(state: State<AppState>, role: String, id: u32) -> CmdResult<()> {
    need_roles(&role, &CLUB_ROLES)?;
    mutate(&state, |w| { need_deal(w, id)?; w.deal_cancel(id) })
}

#[tauri::command]
fn deal_sell(state: State<AppState>, role: String, id: u32, action: String, counter_eur: i64) -> CmdResult<String> {
    need_roles(&role, &CLUB_ROLES)?;
    mutate(&state, |w| { need_deal(w, id)?; w.deal_sell_respond(id, &action, counter_eur * 100) })
}

#[tauri::command]
fn list_player(state: State<AppState>, role: String, player_uid: String, asking_eur: i64, listed: bool) -> CmdResult<String> {
    need_roles(&role, &CLUB_ROLES)?;
    mutate(&state, |w| {
        let p = player_idx(w, &player_uid)?;
        w.need(w.players[p].club.ok_or("joueur sans club")?, &CLUB_ROLES)?;
        if listed { w.list_player(p, asking_eur * 100) } else { w.unlist_player(p); Ok("Joueur retiré de la liste des transferts.".into()) }
    })
}

#[tauri::command]
fn loan_in(state: State<AppState>, role: String, club_uid: String, player_uid: String) -> CmdResult<String> {
    need_roles(&role, &CLUB_ROLES)?;
    mutate(&state, |w| { let c = club_idx(w, &club_uid)?; let p = player_idx(w, &player_uid)?; w.need(c, &CLUB_ROLES)?; w.loan_in(c, p) })
}

#[tauri::command]
fn mail_list(state: State<AppState>, role: String, club_uid: Option<String>) -> CmdResult<serde_json::Value> {
    with_sim(&state, |w| {
        let club = club_uid.and_then(|u| club_idx(w, &u).ok());
        let mut v: Vec<_> = w.mails.iter().filter(|m| m.roles.contains(&role) && (m.club.is_none() || club.is_none() || m.club == club)).collect();
        v.sort_by_key(|m| std::cmp::Reverse((m.day, m.id)));
        let unread = v.iter().filter(|m| !m.read).count();
        serde_json::json!({ "unread": unread, "mails": v.into_iter().take(300).map(|m| serde_json::json!({
            "id": m.id, "date": fws_core::WorldDay(m.day).to_civil().to_string(), "category": m.category, "subject": m.subject, "body": m.body,
            "read": m.read, "starred": m.starred, "done": m.done, "club": m.club.map(|c| w.clubs[c].name.clone()),
            "acts": m.acts.iter().map(|a| serde_json::json!({ "label": a.label, "kind": a.kind, "arg": a.arg })).collect::<Vec<_>>() })).collect::<Vec<_>>() })
    })
}

#[tauri::command]
fn mail_unread(state: State<AppState>, role: String, club_uid: Option<String>) -> CmdResult<usize> {
    with_sim(&state, |w| {
        let club = club_uid.and_then(|u| club_idx(w, &u).ok());
        w.mails.iter().filter(|m| !m.read && m.roles.contains(&role) && (m.club.is_none() || club.is_none() || m.club == club)).count()
    })
}

#[tauri::command]
fn mail_read(state: State<AppState>, id: u32) -> CmdResult<()> {
    mutate(&state, |w| { w.mail_read(id); Ok(()) })
}

#[tauri::command]
fn mail_star(state: State<AppState>, id: u32) -> CmdResult<()> {
    mutate(&state, |w| { w.mail_star(id); Ok(()) })
}

#[tauri::command]
fn mail_action(state: State<AppState>, role: String, id: u32, kind: String, arg: String) -> CmdResult<String> {
    if matches!(kind.as_str(), "deal_accept" | "deal_refuse" | "scout_open" | "sponsor_accept") {
        need_roles(&role, &CLUB_ROLES)?;
    }
    mutate(&state, |w| {
        // Un message de club n'est traité que par une personne en fonction dans ce club.
        let m = w.mails.iter().find(|m| m.id == id).ok_or("message inconnu")?;
        let roles: Vec<&str> = m.roles.iter().map(|r| r.as_str()).collect();
        match m.club {
            Some(c) => w.need(c, &roles)?,
            None if !roles.iter().any(|r| w.holds(r)) => return Err("ce message ne concerne pas vos fonctions".into()),
            None => {}
        }
        w.mail_action(id, &kind, &arg)
    })
}

#[tauri::command]
fn awards_state(state: State<AppState>) -> CmdResult<serde_json::Value> {
    with_sim(&state, |w| serde_json::json!({
        "ceremony": w.ceremony, "history": w.award_history.iter().rev().collect::<Vec<_>>(),
    }))
}

#[tauri::command]
fn award_choose(state: State<AppState>, role: String, key: String, index: usize) -> CmdResult<String> {
    need_mfa(&state, &role)?;
    mutate(&state, |w| w.award_winner(&key, index))
}

#[tauri::command]
fn awards_of(state: State<AppState>, kind: String, uid: String) -> CmdResult<serde_json::Value> {
    with_sim(&state, |w| serde_json::json!(w.award_history.iter().filter(|r| if kind == "player" { r.player_uid.as_deref() == Some(uid.as_str()) } else { r.club_uid == uid })
        .map(|r| serde_json::json!({ "season": r.season, "award": r.award, "winner": r.winner, "club": r.club })).collect::<Vec<_>>()))
}

#[tauri::command]
fn squad_market(state: State<AppState>, club_uid: String) -> CmdResult<serde_json::Value> {
    with_sim(&state, |w| {
        let c = club_idx(w, &club_uid).unwrap_or(0);
        let day = fws_core::WorldDay(w.day);
        let rows: Vec<_> = w.squad(c).into_iter().map(|p| {
            let pl = &w.players[p];
            serde_json::json!({ "uid": pl.uid, "name": pl.name, "age": pl.age(day), "pos": pl.pos.label(), "gen": pl.gen(), "potential": pl.potential,
                "value": w.market_value(p), "wage": pl.wage, "contract_end": pl.contract_end_year,
                "listed": w.listed.iter().find(|(q, _)| *q == p).map(|(_, a)| *a), "loan": w.loan_listed.contains(&p), "number": pl.number, "rank": w.rank_in(c, p) })
        }).collect();
        serde_json::json!(rows)
    })
}

fn table_len(e: &fws_sim::euro::EuroCup) -> usize {
    e.clubs.len()
}

#[tauri::command]
fn euro_state(state: State<AppState>) -> CmdResult<serde_json::Value> {
    with_sim(&state, |w| {
        const STAGES: [&str; 7] = ["Phase de ligue", "Barrages", "Huitièmes", "Quarts", "Demi-finales", "Finale", "Terminée"];
        let cups: Vec<_> = w.euro.iter().map(|e| {
            let table: Vec<_> = w.euro_table(e.cup).iter().enumerate().map(|(i, r)| serde_json::json!({
                "rank": i + 1, "uid": w.clubs[r.club].uid, "name": w.clubs[r.club].name, "country": w.country_name(r.club), "fictional": w.is_fictional(r.club),
                "mireva": w.clubs[r.club].country == "MIR", "p": r.played, "w": r.won, "d": r.drawn, "l": r.lost,
                "gf": r.gf, "ga": r.ga, "pts": r.points })).collect();
            serde_json::json!({ "cup": e.cup, "name": fws_sim::euro::NAMES[e.cup as usize], "season": e.season,
                "stage": STAGES[(e.stage as usize).min(6)], "winner": e.winner.map(|c| w.clubs[c].name.clone()), "table": table, "direct": if table_len(e) <= 16 { 4 } else { 8 }, "playoff": if table_len(e) <= 16 { 12 } else { 24 }, "extra": v10::euro_extra(w, e.cup) })
        }).collect();
        let usc = w.fixtures.iter().find(|f| matches!(f.comp, fws_sim::Competition::UefaSuperCup)).map(|f| serde_json::json!({ "date": fws_core::WorldDay(f.day).to_civil().to_string(), "home": w.clubs[f.home].name, "away": w.clubs[f.away].name, "score": f.result.as_ref().map(|r| (r.hg, r.ag, r.pens)) }));
        serde_json::json!({ "season": w.season, "cups": cups, "supercup": usc, "supercups": w.uefa_supercup, "ballon": w.ballon })
    })
}

#[tauri::command]
fn academy_state(state: State<AppState>, club_uid: String) -> CmdResult<serde_json::Value> {
    with_sim(&state, |w| {
        let c = club_idx(w, &club_uid).unwrap_or(0);
        let pl: Vec<_> = w.players.iter().filter(|p| p.club == Some(c) && p.team != 0).map(|p| serde_json::json!({
            "uid": p.uid, "name": p.name, "team": p.team, "age": w.season - p.birth.0, "pos": p.pos.label(),
            "gen": p.gen(), "potential": p.potential, "apps": p.stats.apps, "goals": p.stats.goals, "assists": p.stats.assists,
            "clean": p.stats.clean_sheets, "rating": if p.stats.apps > 0 { p.stats.rating_sum as f32 / p.stats.apps as f32 / 10.0 } else { 0.0 } })).collect();
        serde_json::json!({ "club": w.clubs[c].name, "quality": w.clubs[c].academy, "controlled": w.clubs[c].controlled,
            "point_cost": fws_sim::params::academy_point_cost(w.level(c)), "players": pl })
    })
}

#[tauri::command]
fn academy_promote(state: State<AppState>, player_uid: String) -> CmdResult<String> {
    mutate(&state, |w| { let p = player_idx(w, &player_uid)?; w.need(w.players[p].club.ok_or("joueur sans club")?, &["president", "sporting_director", "coach"])?; w.promote(p) })
}

#[tauri::command]
fn academy_invest(state: State<AppState>, club_uid: String, euros: i64) -> CmdResult<String> {
    mutate(&state, |w| { let c = club_idx(w, &club_uid)?; w.need(c, &["president"])?; w.invest_academy(c, euros) })
}

#[tauri::command]
fn mfa_state(state: State<AppState>) -> CmdResult<serde_json::Value> {
    with_sim(&state, |w| {
        let lic: Vec<_> = w.clubs.iter().filter(|c| !c.licence).map(|c| (c.uid.clone(), c.name.clone())).collect();
        serde_json::json!({ "investigations": w.investigations, "quotas": w.euro_quotas, "no_licence": lic })
    })
}

#[tauri::command]
fn mfa_sanction(
    state: State<AppState>,
    role: String,
    club_uid: String,
    points: i32,
    fine_euros: i64,
    ban_days: i64,
    reason: String,
) -> CmdResult<()> {
    need_mfa(&state, &role)?;
    if reason.trim().is_empty() {
        return Err("motif obligatoire".into());
    }
    mutate(&state, |w| {
        let c = club_idx(w, &club_uid)?;
        w.sanction(c, points, fine_euros * 100, ban_days, &reason);
        Ok(())
    })
}

/// Éditeur EFL : attributs et potentiel ; le joueur est marqué « édité » et la modification journalisée.
#[tauri::command]
fn efl_edit_player(
    state: State<AppState>,
    role: String,
    uid: String,
    attrs: [u8; 6],
    potential: u8,
) -> CmdResult<PlayerOut> {
    if role != "efl_manager" {
        return Err("édition réservée à l'EFL Manager".into());
    }
    with_sim(&state, |w| w.need_role("efl_manager"))??;
    let (before, after, out) = mutate(&state, |w| {
        let p = player_idx(w, &uid)?;
        let before = format!("{:?} pot {}", w.players[p].attrs, w.players[p].potential);
        w.players[p].attrs = attrs.map(|a| a.clamp(1, 99));
        w.players[p].gen_adj = 0; // le GEN suit désormais les attributs choisis
        w.players[p].potential = potential.clamp(1, 99).max(w.players[p].gen());
        w.players[p].edited = true;
        Ok((
            before,
            format!("{:?} pot {}", w.players[p].attrs, w.players[p].potential),
            player_out(w, p),
        ))
    })?;
    if let Some(s) = state.world.lock().unwrap().as_ref() {
        s.log_edit(
            "efl_manager",
            "player",
            &uid,
            "attributs",
            Some(&before),
            Some(&after),
        )
        .map_err(|e| fail(&state, e))?;
    }
    Ok(out)
}

#[tauri::command]
fn news_list(
    state: State<AppState>,
    offset: i64,
    limit: i64,
    category: Option<String>,
) -> CmdResult<Vec<fws_store::sim::NewsRow>> {
    let g = state.world.lock().unwrap();
    g.as_ref()
        .ok_or("aucun monde ouvert")?
        .news_page(offset, limit, category.as_deref().filter(|c| !c.is_empty()))
        .map_err(|e| fail(&state, e))
}

#[tauri::command]
fn transfers_list(
    state: State<AppState>,
    limit: i64,
) -> CmdResult<Vec<(fws_store::sim::TransferRow, String, String, String)>> {
    let rows = {
        let g = state.world.lock().unwrap();
        g.as_ref()
            .ok_or("aucun monde ouvert")?
            .transfers_page(limit)
            .map_err(|e| fail(&state, e))?
    };
    with_sim(&state, |w| {
        let name = |u: &Option<String>| {
            u.as_ref()
                .and_then(|u| w.clubs.iter().find(|c| &c.uid == u))
                .map(|c| c.name.clone())
                .unwrap_or_else(|| "libre".into())
        };
        rows.into_iter()
            .map(|r| {
                let (f, t) = (name(&r.from_uid), name(&Some(r.to_uid.clone())));
                let fee = money(r.fee);
                (r, f, t, fee)
            })
            .collect()
    })
}

#[tauri::command]
fn archives_list(state: State<AppState>) -> CmdResult<Vec<serde_json::Value>> {
    let g = state.world.lock().unwrap();
    let v = g
        .as_ref()
        .ok_or("aucun monde ouvert")?
        .archives()
        .map_err(|e| fail(&state, e))?;
    Ok(v.into_iter()
        .filter_map(|j| serde_json::from_str(&j).ok())
        .collect())
}

#[tauri::command]
fn export_json(state: State<AppState>, what: String) -> CmdResult<String> {
    with_sim(&state, |w| match what.as_str() {
        "players" => serde_json::to_string_pretty(
            &(0..w.players.len())
                .filter(|&p| !w.players[p].retired)
                .map(|p| player_out(w, p))
                .collect::<Vec<_>>(),
        )
        .unwrap(),
        _ => serde_json::to_string_pretty(
            &(0..w.clubs.len())
                .map(|c| club_row(w, c))
                .collect::<Vec<_>>(),
        )
        .unwrap(),
    })
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let data = app.path().app_data_dir()?;
            let worlds_dir = data.join("Mondes");
            let sandboxes_dir = data.join("Bacs a sable");
            let staging_dir = data.join("Imports en attente");
            let log_dir = app.path().app_log_dir()?;
            for d in [&worlds_dir, &sandboxes_dir, &staging_dir, &log_dir] {
                std::fs::create_dir_all(d)?;
            }
            let state = AppState {
                world: Mutex::new(None),
                worlds_dir,
                sandboxes_dir,
                staging_dir,
                log_path: log_dir.join("journal-technique.log"),
                staged: Mutex::new(None),
                sim: Default::default(),
                cancel: Default::default(),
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
            create_sandbox,
            import_preview,
            import_remap,
            import_apply,
            create_official_world,
            group_fill,
            sim_status,
            sim_start,
            sim_advance,
            sim_cancel,
            standings,
            fixtures,
            match_detail,
            players_search,
            clubs_list,
            club_detail,
            transfer_offer,
            transfer_loan,
            owner_inject,
            set_formation,
            mfa_movements,
            projection,
            set_control,
            mfa_licence,
            mfa_postpone,
            mfa_merge,
            mfa_create,
            mfa_quota,
            mfa_investigate,
            mfa_close,
            mfa_state,
            euro_state,
            delete_world,
            squad_market,
            market_search,
            deal_open,
            deal_state,
            deals_list,
            deal_offer,
            deal_contract,
            deal_cancel,
            deal_sell,
            list_player,
            loan_in,
            mail_list,
            mail_unread,
            mail_read,
            mail_star,
            mail_action,
            awards_state,
            award_choose,
            awards_of,
            lineup_state,
            lineup_auto,
            lineup_save,
            lineup_activate,
            lineup_delete,
            finance_state,
            academy_state,
            academy_promote,
            academy_invest,
            contract_renew,
            contract_release,
            records,
            mfa_validate,
            mfa_sanction,
            efl_edit_player,
            news_list,
            transfers_list,
            archives_list,
            export_json,
            v10::mandates_state,
            v10::mandate_add,
            v10::mandate_remove,
            v10::mandates_set,
            v10::cases_state,
            v10::case_open,
            v10::case_read,
            v10::case_action,
            v10::case_decide,
            v10::debts_state,
            v10::debt_repay,
            v10::cup_state,
            v10::intl_state,
            v10::selection_state,
            v10::selection_call,
            v10::selection_auto,
            v10::player_profile,
            v10::club_honours,
            v10::coach_state,
            v10::coach_fire,
            v10::coach_hire,
            v10::list_loan,
            v10::debt_plan
        ])
        .run(tauri::generate_context!())
        .expect("échec du démarrage de l'application");
}
