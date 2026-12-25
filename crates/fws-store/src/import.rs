//! Écriture des imports (§121) : uniquement après analyse sans erreur et confirmation de l'utilisateur.
//!
//! Garanties :
//! - tout ou rien : un import est une seule transaction ;
//! - avant l'import, un point de restauration est créé et le fichier source est copié ;
//! - une valeur existante n'est jamais écrasée silencieusement : sans l'option `overwrite`, un conflit
//!   est laissé tel quel et rapporté ; avec elle, l'ancienne et la nouvelle valeur vont au journal ;
//! - un champ vide dans le fichier n'efface jamais une valeur existante ;
//! - aucune donnée n'est inventée : seules les valeurs présentes dans le fichier sont écrites.

use crate::saves::{Saves, SnapshotKind};
use crate::world::now_utc;
use crate::{map_busy, Result, Store, StoreError};
use fws_import::{Analysis, ClubRecord};
use fws_rules::Pyramid;
use rusqlite::{params, OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportOptions {
    pub role: String,
    /// Remplacer les valeurs existantes différentes (sinon : conflit conservé et rapporté).
    pub overwrite: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conflict {
    pub entity: String,
    pub uid: String,
    pub field: String,
    pub existing: String,
    pub incoming: String,
    pub overwritten: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportOutcome {
    pub batch_id: i64,
    pub inserted: BTreeMap<String, usize>,
    pub fields_filled: usize,
    pub conflicts: Vec<Conflict>,
    pub restore_point: Option<String>,
}

impl Store {
    /// Inscrit la pyramide dans le monde (divisions, groupes) et la version 1 de son règlement.
    /// Sans effet si la pyramide est déjà présente.
    pub fn seed_pyramid(&mut self, p: &Pyramid) -> Result<()> {
        let has: i64 = self
            .conn
            .query_row("SELECT count(*) FROM division", [], |r| r.get(0))?;
        if has > 0 {
            return Ok(());
        }
        p.validate()
            .map_err(|e| StoreError::Invalid(e.to_string()))?;
        let tx = self
            .conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .map_err(map_busy)?;
        for d in &p.divisions {
            tx.execute(
                "INSERT INTO division (id, level, name) VALUES (?1, ?2, ?3)",
                params![d.id, d.level, d.name],
            )?;
            for g in &d.groups {
                tx.execute(
                    "INSERT INTO division_group (division_id, letter, size) VALUES (?1, ?2, ?3)",
                    params![d.id, g.letter, g.size],
                )?;
            }
        }
        let json = serde_json::to_string(p).expect("pyramide sérialisable");
        tx.execute(
            "INSERT OR IGNORE INTO ruleset_version (ruleset_id, version, effective_from, effective_to, params_json, decided_by_role, decided_at_utc) \
             VALUES ('pyramid/mireva', 1, 0, NULL, ?1, 'mfa', ?2)",
            params![json, now_utc()],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn club_ids(&self) -> Result<std::collections::BTreeSet<String>> {
        let mut st = self.conn.prepare("SELECT uid FROM club")?;
        let v = st
            .query_map([], |r| r.get::<_, String>(0))?
            .collect::<std::result::Result<_, _>>()?;
        Ok(v)
    }

    /// Nombre de clubs par (division, groupe), avec la taille prévue.
    pub fn group_fill(&self) -> Result<Vec<GroupFill>> {
        let mut st = self.conn.prepare(
            "SELECT d.level, d.id, d.name, g.letter, g.size, \
                    (SELECT count(*) FROM club c WHERE c.division_id = d.id AND c.group_letter = g.letter), \
                    (SELECT count(*) FROM club c WHERE c.division_id = d.id AND c.group_letter = g.letter AND (c.name IS NULL OR trim(c.name) = '')) \
             FROM division d JOIN division_group g ON g.division_id = d.id ORDER BY d.level, g.letter",
        )?;
        let v = st
            .query_map([], |r| {
                Ok(GroupFill {
                    level: r.get(0)?,
                    division_id: r.get(1)?,
                    division_name: r.get(2)?,
                    group: r.get(3)?,
                    size: r.get(4)?,
                    clubs: r.get(5)?,
                    unnamed: r.get(6)?,
                })
            })?
            .collect::<std::result::Result<_, _>>()?;
        Ok(v)
    }

    pub fn import_batches(&self) -> Result<Vec<(i64, String, String, String)>> {
        let mut st = self.conn.prepare(
            "SELECT id, at_utc, file_name, outcome_json FROM import_batch ORDER BY id DESC",
        )?;
        let v = st
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
            .collect::<std::result::Result<_, _>>()?;
        Ok(v)
    }

    /// Import complet et protégé : point de restauration, copie du fichier source, puis écriture
    /// en une transaction. `source` est le fichier analysé.
    pub fn import_with_safety(
        &mut self,
        analysis: &Analysis,
        source: &Path,
        opts: &ImportOptions,
    ) -> Result<ImportOutcome> {
        if !analysis.report.importable() {
            return Err(StoreError::Invalid(format!(
                "import refusé : {} erreur(s) à corriger d'abord",
                analysis.report.errors()
            )));
        }
        if !crate::world::ROLES.contains(&opts.role.as_str()) {
            return Err(StoreError::Invalid(format!("rôle inconnu : {}", opts.role)));
        }
        let saves = Saves::for_world(self.path());
        let point = saves.snapshot(
            self,
            SnapshotKind::Restore,
            &format!("Avant import de « {} »", analysis.report.file_name),
        )?;
        let imports = saves.root().join("imports");
        std::fs::create_dir_all(&imports)?;
        let copy = imports.join(format!(
            "{}-{}",
            point.id,
            analysis.report.file_name.replace(['/', '\\'], "_")
        ));
        std::fs::copy(source, &copy)?;
        let mut outcome = self.apply_import(analysis, opts, Some(&copy.display().to_string()))?;
        outcome.restore_point = Some(point.id);
        Ok(outcome)
    }

    /// Écrit une analyse sans erreur, en une transaction.
    pub fn apply_import(
        &mut self,
        analysis: &Analysis,
        opts: &ImportOptions,
        source_copy: Option<&str>,
    ) -> Result<ImportOutcome> {
        if !analysis.report.importable() {
            return Err(StoreError::Invalid(
                "import refusé : le rapport contient des erreurs".into(),
            ));
        }
        let world = self.world()?;
        let provenance = if world.provenance == "official" {
            "official"
        } else {
            "synthetic"
        };
        let tx = self
            .conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .map_err(map_busy)?;
        let report_json = serde_json::to_string(&analysis.report).expect("rapport sérialisable");
        tx.execute(
            "INSERT INTO import_batch (at_utc, world_day, role, file_name, sha256, source_copy, report_json, outcome_json) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, '{}')",
            params![now_utc(), world.current_day, opts.role, analysis.report.file_name, analysis.report.sha256, source_copy, report_json],
        )?;
        let batch = tx.last_insert_rowid();
        let mut out = ImportOutcome {
            batch_id: batch,
            ..Default::default()
        };
        let mut w = Writer {
            tx: &tx,
            batch,
            provenance,
            opts,
            out: &mut out,
            day: world.current_day,
        };

        for c in &analysis.clubs {
            w.club(c)?;
        }
        for s in &analysis.stadiums {
            w.upsert(
                "stadium",
                &s.stadium_id,
                &[
                    ("name", Some(s.name.clone())),
                    ("city", s.city.clone()),
                    ("capacity", s.capacity.map(|n| n.to_string())),
                    ("club_uid", s.club_id.clone()),
                    ("year_built", s.year_built.map(|n| n.to_string())),
                    ("notes", s.notes.clone()),
                ],
            )?;
        }
        for p in &analysis.players {
            w.upsert(
                "player",
                &p.player_id,
                &[
                    ("full_name", Some(p.full_name.clone())),
                    ("birth_date", p.birth_date.clone()),
                    ("nationality", p.nationality.clone()),
                    ("main_position", p.main_position.clone()),
                    ("second_position", p.second_position.clone()),
                    ("strong_foot", p.strong_foot.clone()),
                    ("club_uid", p.club_id.clone()),
                    ("gen_raw", p.gen_raw.clone()),
                    ("potential_raw", p.potential_raw.clone()),
                    ("attributes_raw", p.attributes_raw.clone()),
                    ("portrait_file", p.portrait_file.clone()),
                    ("notes", p.notes.clone()),
                ],
            )?;
        }
        for s in &analysis.staff {
            w.upsert(
                "staff",
                &s.staff_id,
                &[
                    ("full_name", Some(s.full_name.clone())),
                    ("role", s.role.clone()),
                    ("birth_date", s.birth_date.clone()),
                    ("nationality", s.nationality.clone()),
                    ("club_uid", s.club_id.clone()),
                    ("notes", s.notes.clone()),
                ],
            )?;
        }
        let outcome_json = serde_json::to_string(&out).expect("résultat sérialisable");
        tx.execute(
            "UPDATE import_batch SET outcome_json = ?1 WHERE id = ?2",
            params![outcome_json, batch],
        )?;
        tx.commit()?;
        Ok(out)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GroupFill {
    pub level: u8,
    pub division_id: String,
    pub division_name: String,
    pub group: String,
    pub size: u16,
    pub clubs: u16,
    pub unnamed: u16,
}

struct Writer<'a, 'b> {
    tx: &'a Transaction<'b>,
    batch: i64,
    provenance: &'static str,
    opts: &'a ImportOptions,
    out: &'a mut ImportOutcome,
    day: i64,
}

impl Writer<'_, '_> {
    fn log(
        &self,
        entity: &str,
        uid: &str,
        field: &str,
        old: Option<&str>,
        new: Option<&str>,
    ) -> Result<()> {
        self.tx.execute(
            "INSERT INTO edit_log (at_utc, world_day, actor, role, entity, entity_uid, field, old_value, new_value) VALUES (?1, ?2, 'user', ?3, ?4, ?5, ?6, ?7, ?8)",
            params![now_utc(), self.day, self.opts.role, entity, uid, field, old, new],
        )?;
        Ok(())
    }

    fn club(&mut self, c: &ClubRecord) -> Result<()> {
        let (Some(div), Some(group)) = (&c.division_id, &c.group) else {
            return Err(StoreError::Invalid(format!(
                "{} : division ou groupe manquant",
                c.club_id
            )));
        };
        let exists: Option<(String, String)> = self
            .tx
            .query_row(
                "SELECT division_id, group_letter FROM club WHERE uid = ?1",
                params![c.club_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        if exists.is_none() {
            self.tx
                .execute(
                    "INSERT INTO club (uid, division_id, group_letter, provenance, import_batch) VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![c.club_id, div, group, self.provenance, self.batch],
                )
                .map_err(|e| StoreError::Invalid(format!("{} : {e}", c.club_id)))?;
        } else if let Some((d0, g0)) = &exists {
            // Changer un club de division ou de groupe est une décision de la MFA, jamais un effet d'import.
            if d0 != div || g0 != group {
                self.out.conflicts.push(Conflict {
                    entity: "club".into(),
                    uid: c.club_id.clone(),
                    field: "division/groupe".into(),
                    existing: format!("{d0} {g0}"),
                    incoming: format!("{div} {group}"),
                    overwritten: false,
                });
            }
        }
        let fields = [
            ("name", c.name.clone()),
            ("city", c.city.clone()),
            ("stadium_name", c.stadium_name.clone()),
            (
                "stadium_capacity",
                c.stadium_capacity.map(|n| n.to_string()),
            ),
            ("honours", c.honours.clone()),
            ("colors", c.colors.clone()),
            ("nickname", c.nickname.clone()),
            ("logo_file", c.logo_file.clone()),
            ("notes", c.notes.clone()),
        ];
        if exists.is_none() {
            *self.out.inserted.entry("club".into()).or_default() += 1;
            self.log("club", &c.club_id, "created", None, c.name.as_deref())?;
        }
        self.merge("club", &c.club_id, &fields, exists.is_none())
    }

    fn upsert(&mut self, table: &str, uid: &str, fields: &[(&str, Option<String>)]) -> Result<()> {
        let exists: bool = self.tx.query_row(
            &format!("SELECT count(*) FROM {table} WHERE uid = ?1"),
            params![uid],
            |r| r.get::<_, i64>(0),
        )? > 0;
        if !exists {
            let required = &fields[0];
            self.tx.execute(
                &format!("INSERT INTO {table} (uid, {}, provenance, import_batch) VALUES (?1, ?2, ?3, ?4)", required.0),
                params![uid, required.1, self.provenance, self.batch],
            )?;
            *self.out.inserted.entry(table.into()).or_default() += 1;
            self.log(table, uid, "created", None, required.1.as_deref())?;
        }
        self.merge(table, uid, fields, !exists)
    }

    /// Champ par champ : remplit le vide, laisse le vide du fichier sans effet, rapporte ou remplace un conflit.
    fn merge(
        &mut self,
        table: &str,
        uid: &str,
        fields: &[(&str, Option<String>)],
        fresh: bool,
    ) -> Result<()> {
        for (field, incoming) in fields {
            let Some(new) = incoming else { continue };
            let old: Option<String> = self.tx.query_row(
                &format!("SELECT CAST({field} AS TEXT) FROM {table} WHERE uid = ?1"),
                params![uid],
                |r| r.get(0),
            )?;
            match old {
                Some(o) if &o == new => {}
                Some(o) if !o.trim().is_empty() => {
                    let overwrite = self.opts.overwrite;
                    self.out.conflicts.push(Conflict {
                        entity: table.into(),
                        uid: uid.into(),
                        field: (*field).into(),
                        existing: o.clone(),
                        incoming: new.clone(),
                        overwritten: overwrite,
                    });
                    if overwrite {
                        self.tx.execute(
                            &format!("UPDATE {table} SET {field} = ?1 WHERE uid = ?2"),
                            params![new, uid],
                        )?;
                        self.log(table, uid, field, Some(&o), Some(new))?;
                    }
                }
                _ => {
                    self.tx.execute(
                        &format!("UPDATE {table} SET {field} = ?1 WHERE uid = ?2"),
                        params![new, uid],
                    )?;
                    if !fresh {
                        self.out.fields_filled += 1;
                        self.log(table, uid, field, None, Some(new))?;
                    }
                }
            }
        }
        Ok(())
    }
}

/// Problèmes qui empêchent le lancement du monde officiel (§8, D-28) : les divisions 1 à 4 doivent
/// contenir exactement leurs 128 clubs, tous nommés. Les divisions 5 à 9 seront générées (V0.4).
pub fn official_readiness_from(clubs: &[ClubRecord], pyramid: &Pyramid) -> Vec<String> {
    let mut problems = vec![];
    for d in pyramid.divisions.iter().filter(|d| d.level <= 4) {
        for g in &d.groups {
            let in_group: Vec<&ClubRecord> = clubs
                .iter()
                .filter(|c| {
                    c.division_id.as_deref() == Some(&d.id) && c.group.as_deref() == Some(&g.letter)
                })
                .collect();
            if in_group.len() != g.size as usize {
                problems.push(format!(
                    "{} groupe {} : {} club(s) sur {}",
                    d.name,
                    g.letter,
                    in_group.len(),
                    g.size
                ));
            }
            let unnamed = in_group
                .iter()
                .filter(|c| c.name.as_deref().is_none_or(|n| n.trim().is_empty()))
                .count();
            if unnamed > 0 {
                problems.push(format!(
                    "{} groupe {} : {unnamed} club(s) sans nom",
                    d.name, g.letter
                ));
            }
        }
    }
    problems
}

impl Store {
    /// Crée le monde officiel à partir d'une analyse de fichier de clubs complète pour les divisions 1 à 4.
    /// Refusé tant que la moindre donnée exigée manque : rien n'est inventé pour combler un vide.
    pub fn create_official_world(
        path: &Path,
        name: &str,
        seed: u64,
        analysis: &Analysis,
        source: &Path,
        pyramid: &Pyramid,
    ) -> Result<Store> {
        if !analysis.report.importable() {
            return Err(StoreError::Invalid(format!(
                "monde officiel refusé : le fichier contient {} erreur(s)",
                analysis.report.errors()
            )));
        }
        let problems = official_readiness_from(&analysis.clubs, pyramid);
        if !problems.is_empty() {
            return Err(StoreError::Invalid(format!(
                "monde officiel refusé, données manquantes :\n- {}",
                problems.join("\n- ")
            )));
        }
        if path.exists() {
            return Err(StoreError::Invalid(
                "un fichier de monde existe déjà à cet emplacement".into(),
            ));
        }
        let mut s = Store::open(path)?;
        s.create_world(
            &format!("world-official-{seed:016x}"),
            name,
            seed,
            fws_core::Provenance::Official,
        )?;
        s.seed_pyramid(pyramid)?;
        s.import_with_safety(
            analysis,
            source,
            &ImportOptions {
                role: "mfa".into(),
                overwrite: false,
            },
        )?;
        Ok(s)
    }
}
