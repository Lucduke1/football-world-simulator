//! Base de la King's League fournie par l'utilisateur (V0.12) : les 20 clubs et leurs effectifs, active par défaut dans une nouvelle partie.
//! Priorité : texte de l'utilisateur (5 clubs), puis son Excel (6 clubs), puis son fichier Mireva (9 clubs).

use crate::generate::{self, InitClub, InitPlayer};
use crate::model::*;
use crate::world::World;
use fws_rng::Stream;
use fws_rules::pyramid::normalize;
use serde::Deserialize;

const DATA: &str = include_str!("../../../data/world/kings.json");
/// Préfixe des identifiants des joueurs de cette base.
pub const PREFIX: &str = "KL-";

#[derive(Deserialize)]
pub struct KFile {
    pub clubs: Vec<KClub>,
    pub players: Vec<KPlayer>,
}
#[derive(Deserialize)]
pub struct KClub {
    pub uid: String,
    pub name: String,
    pub city: Option<String>,
    pub stadium: Option<String>,
    pub capacity: Option<u32>,
    pub colors: Option<String>,
    pub coach: Option<String>,
    pub honours: Vec<String>,
    pub objective: Option<String>,
}
#[derive(Deserialize)]
pub struct KPlayer {
    pub name: String,
    pub club: String,
    pub pos: String,
    pub gen: u8,
    pub pot: u8,
    pub attrs: [u8; 6],
    pub num: Option<u8>,
    pub birth: Option<String>,
    pub nationality: Option<String>,
    pub alt: Vec<String>,
    pub wage_year: Option<i64>,
    pub contract: Option<i32>,
}

pub fn file() -> KFile {
    serde_json::from_str(DATA).expect("base King's League valide")
}

/// Prépare les données d'entrée : clubs de King's League ajoutés s'ils manquent, effectifs importés de ces clubs remplacés.
pub fn prepare(clubs: &[InitClub], players: &[InitPlayer]) -> (Vec<InitClub>, Vec<InitPlayer>) {
    let f = file();
    let same = |a: &Option<String>, b: &str| a.as_ref().is_some_and(|a| normalize(a) == normalize(b));
    let mut out: Vec<InitClub> = clubs.to_vec();
    if clubs.is_empty() {
        out.extend(f.clubs.iter().map(|k| InitClub {
            uid: k.uid.clone(), name: Some(k.name.clone()), division: "kings-league".into(), group: "A".into(), city: k.city.clone(),
            stadium: k.stadium.clone(), capacity: k.capacity, colors: k.colors.clone(), coach: k.coach.clone(),
        }));
    }
    let uids: Vec<&String> = out.iter().filter(|c| f.clubs.iter().any(|k| same(&c.name, &k.name))).map(|c| &c.uid).collect();
    let names: std::collections::BTreeSet<String> = f.players.iter().map(|p| normalize(&p.name)).collect();
    let keep = players.iter().filter(|p| !p.club_uid.as_ref().is_some_and(|u| uids.contains(&u)) && !names.contains(&normalize(&p.name))).cloned().collect();
    (out, keep)
}

/// Place les joueurs de la base dans leurs clubs. GEN, POT et attributs sont ceux fournis, sans retouche.
pub(crate) fn place(s: &mut Stream, on: bool, clubs: &[Club], players: &mut Vec<Player>, year: i32) {
    if !on {
        return;
    }
    let f = file();
    for (k, x) in f.players.iter().enumerate() {
        let Some(ci) = clubs.iter().position(|c| c.country == "MIR" && normalize(&c.name) == normalize(&x.club)) else { continue };
        let pos = Pos::parse(&x.pos).unwrap_or(Pos::MC);
        let mut p = generate::generated_player(s, format!("{PREFIX}{:04}", k + 1), pos, 60, year, Some(ci), false);
        p.name = x.name.clone();
        let b: Vec<i32> = x.birth.as_deref().unwrap_or("").split('-').filter_map(|v| v.parse().ok()).collect();
        if b.len() == 3 {
            p.birth = (b[0], b[1] as u8, b[2] as u8);
        }
        p.nationality = x.nationality.clone().unwrap_or_default();
        p.attrs = x.attrs;
        p.gen_adj = 0;
        p.gen_adj = (x.gen as i32 - p.gen() as i32) as i8;
        p.potential = x.pot.max(x.gen);
        p.number = x.num.unwrap_or(0);
        p.alt = x.alt.iter().filter_map(|a| Pos::parse(a)).filter(|a| *a != pos).collect();
        p.provenance = Provenance::Official;
        p.wage = match x.wage_year { Some(w) => round_eur(w * 100 / 52), None => generate::wage_for(x.gen, 1) };
        if let Some(y) = x.contract {
            p.contract_end_year = y;
        }
        players.push(p);
    }
}

impl World {
    /// Palmarès et objectifs fournis (saisons d'obtention non précisées : saison 0).
    pub(crate) fn kings_honours(&mut self) {
        for k in file().clubs {
            let Some(c) = self.clubs.iter().position(|c| c.country == "MIR" && normalize(&c.name) == normalize(&k.name)) else { continue };
            self.clubs[c].honours.extend(k.honours.iter().map(|h| (0, h.clone())));
            if let Some(o) = k.objective {
                let ph = std::mem::take(&mut self.clubs[c].philosophy);
                self.clubs[c].philosophy = if ph.is_empty() { format!("Objectif : {o}") } else { format!("{ph} · Objectif : {o}") };
            }
        }
    }
}
