//! Sauvegardes d'un monde (§95 à §98, §120, décision D-23).
//!
//! Un monde vit dans `<dossier>/<nom>.fws`. Ses sauvegardes sont dans `<dossier>/<nom>.saves/` :
//!
//! | Sous-dossier | Contenu | Purge |
//! | --- | --- | --- |
//! | `auto/` | sauvegarde automatique après chaque commande de progression | on garde les `AUTOSAVES_KEPT` plus récentes |
//! | `restore/` | points de restauration créés par l'utilisateur | jamais automatique |
//! | `trash/` | état quitté lors du chargement d'un point de restauration | après `TRASH_DAYS` jours (D-23) |
//!
//! Chaque instantané est une copie SQLite cohérente (`<id>.fws`) accompagnée d'un manifeste
//! (`<id>.json`) qui porte son empreinte SHA-256. Règles :
//! - un instantané n'est créé qu'à partir d'un monde qui passe la vérification d'intégrité ;
//! - il est écrit sous un nom provisoire, vérifié, puis renommé : un instantané visible est toujours complet ;
//! - les anciennes sauvegardes automatiques ne sont purgées qu'après la réussite de la nouvelle ;
//! - charger un point de restauration n'écrase jamais l'état courant : il part d'abord dans la corbeille ;
//! - un point dont l'empreinte ou l'intégrité ne correspond plus est refusé.

use crate::{migrate, Result, Store, StoreError};
use fws_core::clock;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

/// Nombre de sauvegardes automatiques conservées. Décision technique locale, réversible (DECISIONS.md).
pub const AUTOSAVES_KEPT: usize = 5;
/// Durée de conservation de la corbeille, en jours réels (décision D-23).
pub const TRASH_DAYS: i64 = 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SnapshotKind {
    Auto,
    Restore,
    Trash,
}

impl SnapshotKind {
    fn dir(self) -> &'static str {
        match self {
            SnapshotKind::Auto => "auto",
            SnapshotKind::Restore => "restore",
            SnapshotKind::Trash => "trash",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub id: String,
    pub kind: SnapshotKind,
    pub label: String,
    pub created_at_utc: String,
    pub created_unix: i64,
    pub world_uid: String,
    pub world_name: String,
    pub world_day: i64,
    pub world_date: String,
    pub provenance: String,
    pub schema_version: u32,
    pub engine_version: String,
    pub sha256: String,
    pub bytes: u64,
}

/// Gestionnaire des sauvegardes d'un fichier de monde.
pub struct Saves {
    world_path: PathBuf,
    root: PathBuf,
}

fn sha256_file(path: &Path) -> Result<(String, u64)> {
    let bytes = std::fs::read(path)?;
    let digest = Sha256::digest(&bytes);
    Ok((
        digest.iter().map(|b| format!("{b:02x}")).collect(),
        bytes.len() as u64,
    ))
}

fn remove_sidecars(db: &Path) -> Result<()> {
    for ext in ["-wal", "-shm"] {
        let p = PathBuf::from(format!("{}{ext}", db.display()));
        if p.exists() {
            std::fs::remove_file(p)?;
        }
    }
    Ok(())
}

impl Saves {
    pub fn for_world(world_path: impl AsRef<Path>) -> Self {
        let world_path = world_path.as_ref().to_path_buf();
        let mut root = world_path.as_os_str().to_owned();
        root.push(".saves");
        let root = PathBuf::from(root);
        let root = root.with_file_name(
            root.file_name()
                .unwrap()
                .to_string_lossy()
                .replace(".fws.saves", ".saves"),
        );
        Saves { world_path, root }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn dir(&self, kind: SnapshotKind) -> Result<PathBuf> {
        let d = self.root.join(kind.dir());
        std::fs::create_dir_all(&d)?;
        Ok(d)
    }

    /// Identifiant horodaté et strictement croissant dans un dossier : un numéro déjà utilisé,
    /// même par un instantané supprimé depuis, n'est jamais réattribué dans la même seconde.
    fn new_id(&self, kind: SnapshotKind) -> Result<String> {
        let base = clock::iso_utc(clock::unix_now()).replace([':', '-'], "");
        let dir = self.dir(kind)?;
        let mut next = 0u32;
        for entry in std::fs::read_dir(&dir)? {
            let name = entry?.file_name().to_string_lossy().into_owned();
            if let Some(rest) = name.strip_prefix(&format!("{base}-")) {
                if let Some(n) = rest.split('.').next().and_then(|n| n.parse::<u32>().ok()) {
                    next = next.max(n + 1);
                }
            }
        }
        Ok(format!("{base}-{next:04}"))
    }

    /// Crée un instantané vérifié du monde ouvert dans `store`.
    pub fn snapshot(&self, store: &Store, kind: SnapshotKind, label: &str) -> Result<Manifest> {
        // Jamais de sauvegarde à partir d'un monde corrompu : les sauvegardes saines restent intactes.
        store.check_integrity()?;
        let world = store.world()?;
        let dir = self.dir(kind)?;
        let id = self.new_id(kind)?;
        let partial = dir.join(format!("{id}.fws.partial"));
        let result = (|| -> Result<Manifest> {
            {
                let mut dst = Connection::open(&partial)?;
                rusqlite::backup::Backup::new(store.conn(), &mut dst)?.run_to_completion(
                    256,
                    std::time::Duration::ZERO,
                    None,
                )?;
                dst.pragma_update(None, "journal_mode", "DELETE")?;
                migrate::check_integrity(&dst)?;
            }
            let final_db = dir.join(format!("{id}.fws"));
            std::fs::rename(&partial, &final_db)?;
            let (sha256, bytes) = sha256_file(&final_db)?;
            let now = clock::unix_now();
            let m = Manifest {
                id: id.clone(),
                kind,
                label: label.trim().to_string(),
                created_at_utc: clock::iso_utc(now),
                created_unix: now,
                world_uid: world.uid.clone(),
                world_name: world.name.clone(),
                world_day: world.current_day,
                world_date: world.current_date.clone(),
                provenance: world.provenance.clone(),
                schema_version: world.schema_version,
                engine_version: world.engine_version.clone(),
                sha256,
                bytes,
            };
            let tmp = dir.join(format!("{id}.json.partial"));
            std::fs::write(
                &tmp,
                serde_json::to_vec_pretty(&m).expect("manifeste sérialisable"),
            )?;
            std::fs::rename(&tmp, dir.join(format!("{id}.json")))?;
            Ok(m)
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(&partial);
            let _ = std::fs::remove_file(dir.join(format!("{id}.fws")));
        }
        result
    }

    /// Sauvegarde automatique (§96), puis purge des plus anciennes au-delà de `AUTOSAVES_KEPT`.
    /// La purge n'a lieu qu'une fois la nouvelle sauvegarde écrite et vérifiée.
    pub fn autosave(&self, store: &Store) -> Result<Manifest> {
        let m = self.snapshot(store, SnapshotKind::Auto, "Sauvegarde automatique")?;
        let all = self.list(SnapshotKind::Auto)?;
        for old in all.iter().skip(AUTOSAVES_KEPT) {
            self.delete(old)?;
        }
        Ok(m)
    }

    /// Instantanés d'un type, du plus récent au plus ancien. Un manifeste illisible est ignoré.
    pub fn list(&self, kind: SnapshotKind) -> Result<Vec<Manifest>> {
        let dir = self.dir(kind)?;
        let mut out = vec![];
        for entry in std::fs::read_dir(&dir)? {
            let p = entry?.path();
            if p.extension().and_then(|e| e.to_str()) == Some("json") {
                if let Ok(m) = serde_json::from_slice::<Manifest>(&std::fs::read(&p)?) {
                    out.push(m);
                }
            }
        }
        out.sort_by(|a, b| (b.created_unix, &b.id).cmp(&(a.created_unix, &a.id)));
        Ok(out)
    }

    fn files(&self, m: &Manifest) -> Result<(PathBuf, PathBuf)> {
        let dir = self.dir(m.kind)?;
        Ok((
            dir.join(format!("{}.fws", m.id)),
            dir.join(format!("{}.json", m.id)),
        ))
    }

    fn delete(&self, m: &Manifest) -> Result<()> {
        let (db, json) = self.files(m)?;
        if json.exists() {
            std::fs::remove_file(json)?;
        }
        if db.exists() {
            std::fs::remove_file(db)?;
        }
        Ok(())
    }

    /// Vérifie qu'un instantané est intact : empreinte identique au manifeste et intégrité SQLite.
    pub fn verify(&self, m: &Manifest) -> Result<()> {
        let (db, _) = self.files(m)?;
        if !db.exists() {
            return Err(StoreError::Integrity(format!(
                "fichier de sauvegarde absent : {}",
                m.id
            )));
        }
        let (sha, _) = sha256_file(&db)?;
        if sha != m.sha256 {
            return Err(StoreError::Integrity(format!(
                "empreinte différente pour la sauvegarde {} : fichier modifié ou corrompu",
                m.id
            )));
        }
        let conn = Connection::open_with_flags(&db, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        migrate::check_integrity(&conn)
    }

    /// Remplace le monde courant par l'instantané `m`. Le monde doit être fermé (aucun `Store` ouvert).
    /// L'état courant est d'abord copié dans la corbeille ; rien n'est perdu.
    /// Renvoie le manifeste de l'état placé dans la corbeille.
    pub fn restore(&self, m: &Manifest) -> Result<Manifest> {
        self.verify(m)?;
        let (src, _) = self.files(m)?;
        let trashed = {
            let live = Store::open(&self.world_path)?;
            let live_world = live.world()?;
            if live_world.provenance != m.provenance {
                return Err(StoreError::Invalid(format!(
                    "refusé : cette sauvegarde vient d'un monde « {} » et le monde courant est « {} » ; \
                     un bac à sable ne remplace jamais le monde principal",
                    m.provenance, live_world.provenance
                )));
            }
            self.snapshot(
                &live,
                SnapshotKind::Trash,
                &format!("Remplacé par « {} » du {}", m.label, m.created_at_utc),
            )?
        };
        let tmp = crate::migrating_path(&self.world_path).with_extension("restoring");
        std::fs::copy(&src, &tmp)?;
        remove_sidecars(&self.world_path)?;
        std::fs::rename(&tmp, &self.world_path)?;
        // Le fichier restauré peut venir d'un schéma plus ancien : `Store::open` le migre sur copie.
        Store::open(&self.world_path)?;
        Ok(trashed)
    }

    /// Supprime de la corbeille les états plus vieux que `TRASH_DAYS` jours (D-23).
    /// Renvoie le nombre d'états supprimés.
    pub fn purge_trash(&self, now_unix: i64) -> Result<usize> {
        let limit = now_unix - TRASH_DAYS * 86_400;
        let mut n = 0;
        for m in self.list(SnapshotKind::Trash)? {
            if m.created_unix < limit {
                self.delete(&m)?;
                n += 1;
            }
        }
        Ok(n)
    }

    /// Crée un bac à sable (§98) : copie indépendante du monde, marquée `sandbox`, dans `sandbox_dir`.
    /// Aucune fonction ne recopie un bac à sable vers le monde principal.
    pub fn create_sandbox(store: &Store, sandbox_dir: &Path, file_stem: &str) -> Result<PathBuf> {
        store.check_integrity()?;
        std::fs::create_dir_all(sandbox_dir)?;
        let path = sandbox_dir.join(format!("{file_stem}.fws"));
        if path.exists() {
            return Err(StoreError::Invalid(format!(
                "un bac à sable nommé « {file_stem} » existe déjà"
            )));
        }
        {
            let mut dst = Connection::open(&path)?;
            rusqlite::backup::Backup::new(store.conn(), &mut dst)?.run_to_completion(
                256,
                std::time::Duration::ZERO,
                None,
            )?;
        }
        let mut sb = Store::open(&path)?;
        sb.mark_as_sandbox()?;
        Ok(path)
    }
}

impl Store {
    pub(crate) fn mark_as_sandbox(&mut self) -> Result<()> {
        let w = self.world()?;
        let tx = self
            .conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .map_err(crate::map_busy)?;
        tx.execute("UPDATE world SET provenance = 'sandbox' WHERE id = 1", [])?;
        tx.execute(
            "INSERT INTO edit_log (at_utc, world_day, actor, role, entity, entity_uid, field, old_value, new_value) \
             VALUES (?1, ?2, 'user', 'system', 'world', ?3, 'provenance', ?4, 'sandbox')",
            rusqlite::params![clock::iso_now(), w.current_day, w.uid, w.provenance],
        )?;
        tx.commit()?;
        Ok(())
    }
}
