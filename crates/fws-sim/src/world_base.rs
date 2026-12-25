//! Base mondiale incluse dans le jeu (« Reste du monde - Osiris.xlsx », convertie en data/world/world.json).
//! Les clubs étrangers ne jouent que les compétitions européennes ; ils restent hors de l'économie de Miréva.
use crate::generate;
use crate::model::*;
use serde::Deserialize;

const DATA: &str = include_str!("../../../data/world/world.json");

#[derive(Deserialize)]
struct Base {
    clubs: Vec<WClub>,
    players: Vec<WPlayer>,
}
#[derive(Deserialize)]
struct WClub {
    uid: String,
    name: String,
    iso: Option<String>,
    country: String,
    stadium: Option<String>,
    capacity: Option<u32>,
    colors: Option<String>,
    lo: u8,
    hi: u8,
}
#[derive(Deserialize)]
struct WPlayer {
    uid: String,
    name: String,
    birth: Option<String>,
    nationality: Option<String>,
    pos: String,
    potential: u8,
    attrs: Vec<u8>,
    club: Option<String>,
    #[serde(default)]
    generated: bool,
}

/// Ajoute les clubs et joueurs de la base mondiale. Renvoie le nombre de clubs ajoutés.
pub fn add_to(clubs: &mut Vec<Club>, players: &mut Vec<Player>, year: i32) -> usize {
    let base: Base = serde_json::from_str(DATA).expect("base mondiale valide");
    let first = clubs.len();
    for c in &base.clubs {
        let iso = c.iso.clone().unwrap_or_else(|| c.country.chars().take(3).collect::<String>().to_uppercase());
        clubs.push(Club {
            uid: c.uid.clone(),
            name: c.name.clone(),
            division: String::new(),
            group: String::new(),
            city: c.country.clone(),
            stadium: c.stadium.clone().unwrap_or_else(|| format!("Stade de {}", c.name)),
            capacity: c.capacity.unwrap_or(25_000 + (c.hi.saturating_sub(70) as u32) * 2_500),
            colors: c.colors.clone().unwrap_or_default(),
            reputation: c.hi.min(99),
            // Trésorerie provisoire des clubs étrangers, selon leur niveau.
            balance: ((c.hi as i64 - 60).max(2) * (c.hi as i64 - 60).max(2) / 6 + 5) * 1_000_000_00,
            controlled: false,
            coach: Coach { name: format!("Entraîneur de {}", c.name), quality: (c.lo / 2 + c.hi / 2), provenance: Provenance::Generated },
            provenance: Provenance::Official,
            points_penalty: 0,
            transfer_ban_until: 0,
            formation: default_formation(),
            licence: true,
            country: iso,
            gen_range: Some((c.lo, c.hi)),
            academy: 50,
            lineups: vec![],
            active_lineup: 0,
            kind: 0,
            philosophy: String::new(),
            tactics: vec![],
            debts: vec![],
            honours: vec![],
        });
    }
    let mut s = fws_rng::WorldSeed(2027).stream("world-base");
    for p in &base.players {
        let Some(ci) = p.club.as_ref().and_then(|u| clubs[first..].iter().position(|c| &c.uid == u)).map(|i| i + first) else { continue };
        let pos = Pos::parse(&p.pos).unwrap_or(Pos::MC);
        let birth = p
            .birth
            .as_ref()
            .and_then(|b| {
                let v: Vec<i32> = b.split('-').filter_map(|x| x.parse().ok()).collect();
                (v.len() == 3).then(|| (v[0], v[1] as u8, v[2] as u8))
            })
            .unwrap_or((year - 25, 1, 1));
        let mut pl = generate::generated_player(&mut s, p.uid.clone(), pos, 60, year, Some(ci), false);
        pl.name = p.name.clone();
        pl.birth = birth;
        pl.nationality = p.nationality.clone().unwrap_or_default();
        if p.attrs.len() == 6 {
            pl.attrs.copy_from_slice(&p.attrs);
        }
        pl.potential = p.potential.max(pl.gen());
        pl.provenance = if p.generated { Provenance::Generated } else { Provenance::Official };
        pl.wage = generate::wage_for(pl.gen(), 1);
        players.push(pl);
    }
    base.clubs.len()
}
