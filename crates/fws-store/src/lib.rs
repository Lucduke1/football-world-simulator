//! Persistance d'un monde : un fichier SQLite par monde, mode WAL, un seul écrivain.
//!
//! Règles (§117, §120) :
//! - toute écriture passe par une transaction `IMMEDIATE` ; un second écrivain échoue proprement ;
//! - une migration se fait sur une copie, vérifiée, puis substituée à l'original ;
//!   si quoi que ce soit échoue, l'original n'a pas bougé ;
//! - une copie de migration abandonnée (coupure) est écartée à l'ouverture suivante.

mod contracts;
pub mod import;
mod migrate;
pub mod saves;
pub mod sim;
mod world;

pub use import::{official_readiness_from, Conflict, GroupFill, ImportOptions, ImportOutcome};
pub use migrate::{migrate_file, Migration, LATEST_SCHEMA, MIGRATIONS};
pub use world::{EditEntry, WorldInfo};

use rusqlite::{Connection, OpenFlags};
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("base de données : {0}")]
    Sql(#[from] rusqlite::Error),
    #[error("fichier : {0}")]
    Io(#[from] std::io::Error),
    #[error("la base est verrouillée par un autre écrivain")]
    Busy,
    #[error("vérification d'intégrité échouée : {0}")]
    Integrity(String),
    #[error("version de schéma {found} inconnue de ce logiciel (le plus récent connu : {known})")]
    SchemaTooNew { found: u32, known: u32 },
    #[error("migration impossible de {from} vers {to} : {reason}")]
    Migration { from: u32, to: u32, reason: String },
    #[error("monde absent de ce fichier")]
    NoWorld,
    #[error("valeur refusée : {0}")]
    Invalid(String),
}

pub type Result<T> = std::result::Result<T, StoreError>;

pub(crate) fn map_busy(e: rusqlite::Error) -> StoreError {
    match e {
        rusqlite::Error::SqliteFailure(f, _)
            if matches!(
                f.code,
                rusqlite::ErrorCode::DatabaseBusy | rusqlite::ErrorCode::DatabaseLocked
            ) =>
        {
            StoreError::Busy
        }
        other => StoreError::Sql(other),
    }
}

/// Chemin de la copie de travail d'une migration en cours.
pub fn migrating_path(path: &Path) -> PathBuf {
    let mut p = path.as_os_str().to_owned();
    p.push(".fws-migrating");
    PathBuf::from(p)
}

pub struct Store {
    conn: Connection,
    path: PathBuf,
}

impl Store {
    /// Ouvre (ou crée) un fichier de monde et le porte au schéma le plus récent.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        Self::discard_abandoned_migration(&path)?;
        if path.exists() {
            migrate::migrate_file(&path, LATEST_SCHEMA)?;
        }
        let conn = Self::connect(&path)?;
        let mut store = Store { conn, path };
        if store.schema_version()? == 0 {
            // Fichier neuf : la migration se fait sur place, il n'y a rien à protéger.
            migrate::apply_in_place(&mut store.conn, 0, LATEST_SCHEMA)?;
        }
        store.check_integrity()?;
        Ok(store)
    }

    /// Ouvre sans migrer (diagnostic, tests).
    pub fn open_raw(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        Ok(Store {
            conn: Self::connect(&path)?,
            path,
        })
    }

    pub(crate) fn connect(path: &Path) -> Result<Connection> {
        let conn = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_WRITE
                | OpenFlags::SQLITE_OPEN_CREATE
                | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        conn.busy_timeout(Duration::from_millis(250))?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.pragma_update(None, "synchronous", "FULL")?;
        Ok(conn)
    }

    fn discard_abandoned_migration(path: &Path) -> Result<()> {
        let tmp = migrating_path(path);
        for p in [
            tmp.clone(),
            PathBuf::from(format!("{}-wal", tmp.display())),
            PathBuf::from(format!("{}-shm", tmp.display())),
            tmp.with_extension("restoring"),
        ] {
            if p.exists() {
                std::fs::remove_file(&p)?;
            }
        }
        Ok(())
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn conn(&self) -> &Connection {
        &self.conn
    }

    pub fn schema_version(&self) -> Result<u32> {
        Ok(self
            .conn
            .pragma_query_value(None, "user_version", |r| r.get::<_, u32>(0))?)
    }

    /// Intégrité physique et clés étrangères.
    pub fn check_integrity(&self) -> Result<()> {
        migrate::check_integrity(&self.conn)
    }
}

#[doc(hidden)]
pub fn migrate_file_for_tests(path: &Path, to: u32) -> Result<()> {
    migrate::migrate_file(path, to)
}

#[doc(hidden)]
pub fn set_fail_at_for_tests(step: Option<&'static str>) {
    migrate::FAIL_AT.with(|f| f.set(step));
}
