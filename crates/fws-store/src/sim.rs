//! Persistance du monde simulé.

use crate::world::now_utc;
use crate::{map_busy, Result, Store, StoreError};
use fws_sim::generate::{InitClub, InitPlayer};
use fws_sim::World;
use rusqlite::{params, OptionalExtension};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct NewsRow {
    pub day: i64,
    pub date: String,
    pub category: String,
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct LedgerRow {
    pub day: i64,
    pub date: String,
    pub amount: i64,
    pub kind: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TransferRow {
    pub day: i64,
    pub date: String,
    pub player: String,
    pub player_uid: String,
    pub from_uid: Option<String>,
    pub to_uid: String,
    pub fee: i64,
    pub kind: String,
}

fn date(day: i64) -> String {
    fws_core::WorldDay(day).to_civil().to_string()
}

fn parse_attrs(raw: &str) -> Option<[u8; 6]> {
    let keys = [
        "speed",
        "shooting",
        "passing",
        "dribbling",
        "defending",
        "physical",
    ];
    let mut out = [0u8; 6];
    for (i, k) in keys.iter().enumerate() {
        let v = raw
            .split(';')
            .find_map(|kv| kv.strip_prefix(&format!("{k}=")))?;
        out[i] = v.trim().parse::<f64>().ok()?.round().clamp(1.0, 99.0) as u8;
    }
    Some(out)
}

impl Store {
    pub fn has_sim(&self) -> Result<bool> {
        Ok(self
            .conn
            .query_row("SELECT count(*) FROM sim_state", [], |r| r.get::<_, i64>(0))?
            > 0)
    }

    /// Crée le monde simulé à partir des clubs et joueurs présents dans la base (importés),
    /// en générant ce qui manque, marqué comme généré.
    pub fn start_simulation(&mut self) -> Result<World> {
        self.start_simulation_with(false)
    }

    /// `kings` : base de la King's League intégrée au jeu (option de la nouvelle partie, active par défaut dans l'application).
    pub fn start_simulation_with(&mut self, kings: bool) -> Result<World> {
        if self.has_sim()? {
            return Err(StoreError::Invalid(
                "la simulation de ce monde a déjà commencé".into(),
            ));
        }
        let seed = self.world()?.root_seed;
        let mut st = self.conn.prepare("SELECT uid, name, division_id, group_letter, city, stadium_name, stadium_capacity, colors FROM club")?;
        let clubs: Vec<InitClub> = st
            .query_map([], |r| {
                Ok(InitClub {
                    uid: r.get(0)?,
                    name: r.get(1)?,
                    division: r.get(2)?,
                    group: r.get(3)?,
                    city: r.get(4)?,
                    stadium: r.get(5)?,
                    capacity: r.get::<_, Option<i64>>(6)?.map(|n| n as u32),
                    colors: r.get(7)?,
                    coach: None,
                })
            })?
            .collect::<std::result::Result<_, _>>()?;
        drop(st);
        let mut clubs = clubs;
        let mut st = self.conn.prepare("SELECT club_uid, full_name FROM staff WHERE (role IN ('Principal', 'Entraîneur', 'Entraîneur principal') OR role LIKE 'Entraîneur principal%') AND club_uid IS NOT NULL")?;
        let coaches: Vec<(String, String)> = st
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<std::result::Result<_, _>>()?;
        drop(st);
        for (club, name) in coaches {
            if let Some(c) = clubs.iter_mut().find(|c| c.uid == club) {
                c.coach = Some(name);
            }
        }
        let mut st = self.conn.prepare("SELECT uid, full_name, birth_date, nationality, main_position, club_uid, gen_raw, potential_raw, attributes_raw FROM player")?;
        let players: Vec<InitPlayer> = st
            .query_map([], |r| {
                let gen: Option<String> = r.get(6)?;
                let pot: Option<String> = r.get(7)?;
                let attrs: Option<String> = r.get(8)?;
                Ok(InitPlayer {
                    uid: r.get(0)?,
                    name: r.get(1)?,
                    birth: r.get(2)?,
                    nationality: r.get(3)?,
                    pos: r.get(4)?,
                    club_uid: r.get(5)?,
                    gen: gen
                        .and_then(|g| g.trim().parse::<f64>().ok())
                        .map(|g| g.clamp(1.0, 99.0) as u8),
                    potential: pot
                        .and_then(|g| g.trim().parse::<f64>().ok())
                        .map(|g| g.clamp(1.0, 99.0) as u8),
                    attrs: attrs.as_deref().and_then(parse_attrs),
                })
            })?
            .collect::<std::result::Result<_, _>>()?;
        drop(st);
        let mut w = World::new_with(seed, fws_rules::official_pyramid(), &clubs, &players, kings);
        w.welcome_all();
        self.save_world(&mut w)?;
        Ok(w)
    }

    pub fn load_world(&self) -> Result<Option<World>> {
        let json: Option<String> = self
            .conn
            .query_row("SELECT state_json FROM sim_state WHERE id = 1", [], |r| {
                r.get(0)
            })
            .optional()?;
        match json {
            Some(j) => {
                let mut w: World = serde_json::from_str(&j).map_err(|e| StoreError::Integrity(format!("état du monde illisible : {e}")))?;
                // Partie d'une version antérieure : complétée ici, écrite à la prochaine sauvegarde.
                w.upgrade();
                Ok(Some(w))
            }
            None => Ok(None),
        }
    }

    /// Enregistre l'état et vide l'historique en attente, en une transaction.
    pub fn save_world(&mut self, w: &mut World) -> Result<()> {
        let state = serde_json::to_string(&*w).expect("monde sérialisable");
        let ob = std::mem::take(&mut w.outbox);
        let uid = |c: usize| w.clubs[c].uid.clone();
        let tx = self
            .conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .map_err(map_busy)?;
        {
            let mut ins = tx.prepare("INSERT OR REPLACE INTO match_result (season, fixture_id, day, competition, home_uid, away_uid, home_goals, away_goals, result_json) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)")?;
            for (f, r) in &ob.results {
                let comp = f.comp.label(&|d| w.division_name(d));
                ins.execute(params![
                    w.season_of(f.day),
                    f.id,
                    f.day,
                    comp,
                    uid(f.home),
                    uid(f.away),
                    r.hg,
                    r.ag,
                    serde_json::to_string(r).unwrap()
                ])?;
            }
            let mut ins = tx.prepare(
                "INSERT INTO ledger (day, club_uid, amount, kind, label) VALUES (?1,?2,?3,?4,?5)",
            )?;
            for l in &ob.ledger {
                ins.execute(params![l.day, uid(l.club), l.amount, l.kind, l.label])?;
            }
            let mut ins = tx.prepare("INSERT INTO transfer_log (day, player_uid, player_name, from_uid, to_uid, fee, kind) VALUES (?1,?2,?3,?4,?5,?6,?7)")?;
            for t in &ob.transfers {
                ins.execute(params![
                    t.day,
                    w.players[t.player].uid,
                    w.players[t.player].name,
                    t.from.map(uid),
                    uid(t.to),
                    t.fee,
                    t.kind
                ])?;
            }
            let mut ins =
                tx.prepare("INSERT INTO news (day, category, title, body) VALUES (?1,?2,?3,?4)")?;
            for n in &ob.news {
                ins.execute(params![n.day, n.category, n.title, n.body])?;
            }
            let mut ins =
                tx.prepare("INSERT OR REPLACE INTO season_archive (season, json) VALUES (?1,?2)")?;
            for a in &ob.archives {
                ins.execute(params![a.season, serde_json::to_string(a).unwrap()])?;
            }
            let mut ins = tx.prepare("INSERT OR REPLACE INTO player_season (season, player_uid, json) VALUES (?1,?2,?3)")?;
            for l in &ob.seasons {
                ins.execute(params![l.season, l.uid, serde_json::to_string(l).unwrap()])?;
            }
        }
        tx.execute("INSERT OR REPLACE INTO sim_state (id, season, day, state_json, saved_at) VALUES (1, ?1, ?2, ?3, ?4)", params![w.season, w.day, state, now_utc()])?;
        tx.execute(
            "UPDATE world SET current_day = ?1 WHERE id = 1",
            params![w.day],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn news_page(
        &self,
        offset: i64,
        limit: i64,
        category: Option<&str>,
    ) -> Result<Vec<NewsRow>> {
        let mut st = self.conn.prepare("SELECT day, category, title, body FROM news WHERE (?3 IS NULL OR category = ?3) ORDER BY day DESC, id DESC LIMIT ?1 OFFSET ?2")?;
        let v = st
            .query_map(params![limit, offset, category], |r| {
                let d: i64 = r.get(0)?;
                Ok(NewsRow {
                    day: d,
                    date: date(d),
                    category: r.get(1)?,
                    title: r.get(2)?,
                    body: r.get(3)?,
                })
            })?
            .collect::<std::result::Result<_, _>>()?;
        Ok(v)
    }

    pub fn ledger_for(&self, club_uid: &str, limit: i64) -> Result<Vec<LedgerRow>> {
        let mut st = self.conn.prepare("SELECT day, amount, kind, label FROM ledger WHERE club_uid = ?1 ORDER BY id DESC LIMIT ?2")?;
        let v = st
            .query_map(params![club_uid, limit], |r| {
                let d: i64 = r.get(0)?;
                Ok(LedgerRow {
                    day: d,
                    date: date(d),
                    amount: r.get(1)?,
                    kind: r.get(2)?,
                    label: r.get(3)?,
                })
            })?
            .collect::<std::result::Result<_, _>>()?;
        Ok(v)
    }

    /// Totaux par nature pour un club (depuis le début).
    /// Résumé d'une partie pour l'écran d'accueil : saison, jour, date de dernière sauvegarde, clubs contrôlés.
    pub fn save_summary(&self) -> Option<(i32, i64, String, Vec<String>)> {
        let row: Option<(i32, i64, String)> = self.conn.query_row("SELECT season, day, saved_at FROM sim_state WHERE id = 1", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).ok();
        let (season, day, at) = row?;
        let names: Vec<String> = self
            .conn
            .prepare("SELECT json_extract(c.value, '$.name') FROM sim_state, json_each(sim_state.state_json, '$.clubs') AS c WHERE sim_state.id = 1 AND json_extract(c.value, '$.controlled') = 1 AND coalesce(json_extract(c.value, '$.kind'), 0) <> 1")
            .ok()
            .and_then(|mut st| st.query_map([], |r| r.get::<_, String>(0)).ok().map(|it| it.flatten().collect()))
            .unwrap_or_default();
        Some((season, day, at, names))
    }

    pub fn ledger_totals(&self, club_uid: &str) -> Result<Vec<(String, i64)>> {
        let mut st = self.conn.prepare(
            "SELECT kind, sum(amount) FROM ledger WHERE club_uid = ?1 GROUP BY kind ORDER BY kind",
        )?;
        let v = st
            .query_map(params![club_uid], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<std::result::Result<_, _>>()?;
        Ok(v)
    }

    pub fn transfers_page(&self, limit: i64) -> Result<Vec<TransferRow>> {
        self.transfers_where(None, limit)
    }

    /// Transferts et prêts d'un joueur, du plus récent au plus ancien.
    pub fn transfers_of(&self, player_uid: &str) -> Result<Vec<TransferRow>> {
        self.transfers_where(Some(player_uid), 200)
    }

    /// Lignes de carrière archivées d'un joueur (JSON), de la plus récente à la plus ancienne.
    pub fn player_seasons(&self, player_uid: &str) -> Result<Vec<String>> {
        let mut st = self.conn.prepare("SELECT json FROM player_season WHERE player_uid = ?1 ORDER BY season DESC")?;
        let v = st.query_map(params![player_uid], |r| r.get(0))?.collect::<std::result::Result<_, _>>()?;
        Ok(v)
    }

    fn transfers_where(&self, player_uid: Option<&str>, limit: i64) -> Result<Vec<TransferRow>> {
        let mut st = self.conn.prepare("SELECT day, player_name, from_uid, to_uid, fee, kind, player_uid FROM transfer_log WHERE (?2 IS NULL OR player_uid = ?2) ORDER BY id DESC LIMIT ?1")?;
        let v = st
            .query_map(params![limit, player_uid], |r| {
                let d: i64 = r.get(0)?;
                Ok(TransferRow {
                    day: d,
                    date: date(d),
                    player: r.get(1)?,
                    from_uid: r.get(2)?,
                    to_uid: r.get(3)?,
                    fee: r.get(4)?,
                    kind: r.get(5)?,
                    player_uid: r.get(6)?,
                })
            })?
            .collect::<std::result::Result<_, _>>()?;
        Ok(v)
    }

    pub fn match_result_json(&self, season: i32, fixture_id: u32) -> Result<Option<String>> {
        Ok(self
            .conn
            .query_row(
                "SELECT result_json FROM match_result WHERE season = ?1 AND fixture_id = ?2",
                params![season, fixture_id],
                |r| r.get(0),
            )
            .optional()?)
    }

    pub fn archives(&self) -> Result<Vec<String>> {
        let mut st = self
            .conn
            .prepare("SELECT json FROM season_archive ORDER BY season DESC")?;
        let v = st
            .query_map([], |r| r.get(0))?
            .collect::<std::result::Result<_, _>>()?;
        Ok(v)
    }

    /// Somme du journal d'un club : doit égaler son solde moins le solde initial (invariant §108).
    pub fn ledger_sum(&self, club_uid: &str) -> Result<i64> {
        Ok(self.conn.query_row(
            "SELECT coalesce(sum(amount), 0) FROM ledger WHERE club_uid = ?1",
            params![club_uid],
            |r| r.get(0),
        )?)
    }
}
