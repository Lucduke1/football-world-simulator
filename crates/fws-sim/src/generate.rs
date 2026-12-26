//! Création du monde : clubs fournis + clubs générés pour combler la pyramide ; effectifs fournis +
//! joueurs générés pour compléter (jamais à la place d'un joueur fourni). Tout ce qui est généré est marqué.

use crate::model::*;
use crate::names;
use fws_core::WorldDay;
use crate::params;
use fws_rng::{Stream, WorldSeed};
use fws_rules::Pyramid;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InitClub {
    pub uid: String,
    pub name: Option<String>,
    pub division: String,
    pub group: String,
    pub city: Option<String>,
    pub stadium: Option<String>,
    pub capacity: Option<u32>,
    pub colors: Option<String>,
    pub coach: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InitPlayer {
    pub uid: String,
    pub name: String,
    pub birth: Option<String>,
    pub nationality: Option<String>,
    pub pos: Option<String>,
    pub club_uid: Option<String>,
    pub gen: Option<u8>,
    pub potential: Option<u8>,
    /// vitesse, tir, passes, dribbles, défense, physique
    pub attrs: Option<[u8; 6]>,
}

pub const CONTROLLED: [&str; 5] = ["Impérial", "Immortal", "Origin", "Valiant", "Paradise"];
pub const CAREERS: [&str; 3] = ["Alexandre Genestet", "Dmitri Genestet", "Laurent Genestet"];

fn level_of(p: &Pyramid, div: &str) -> u8 {
    p.division(div).map(|d| d.level).unwrap_or(9)
}

pub fn gen_attrs(s: &mut Stream, pos: Pos, target: i32) -> [u8; 6] {
    let w = params::gen_weights(pos);
    let mut a = [0u8; 6];
    for i in 0..6 {
        let spread = s.below(17) as i32 - 8;
        let bias = if w[i] >= 25 {
            6
        } else if w[i] == 0 {
            -12
        } else {
            0
        };
        a[i] = (target + spread + bias).clamp(15, 95) as u8;
    }
    a
}

/// Baisse du GEN des seuls joueurs générés par le jeu (décision de l'utilisateur) : 2 ou 3 points.
pub fn generated_malus(s: &mut Stream) -> i32 {
    2 + s.below(2) as i32
}

pub fn generated_player(
    s: &mut Stream,
    uid: String,
    pos: Pos,
    level_gen: i32,
    year: i32,
    club: Option<ClubIdx>,
    young: bool,
) -> Player {
    let age = if young {
        16 + s.below(3) as i32
    } else {
        18 + s.below(16) as i32
    };
    // level_gen = borne basse de la fourchette du niveau (15 points de large).
    // V0.12 : les joueurs générés par le jeu perdent 2 à 3 points de GEN.
    let target = level_gen - 3 - generated_malus(s) + s.below(16) as i32 - if young { 10 } else { 0 };
    let mut p = Player {
        uid,
        name: names::person(s),
        birth: (year - age, 1 + s.below(12) as u8, 1 + s.below(28) as u8),
        nationality: "Miréva".into(),
        pos,
        attrs: gen_attrs(s, pos, target),
        potential: 0,
        club,
        contract_end_year: year + 1 + s.below(4) as i32,
        wage: 0,
        form: 0,
        morale: 10,
        fatigue: 0,
        injured_until: 0,
        suspended: 0,
        provenance: Provenance::Generated,
        retired: false,
        stats: SeasonStats::default(),
        team: 0,
        career_goals: 0,
        career_apps: 0,
        edited: false,
        profile: String::new(),
        alt: vec![],
        caps: (0, 0),
        caps_season: (0, 0),
        start: (0, 0),
        spells: vec![],
        at_arrival: (0, 0, 0),
        titles: vec![],
        pos_changes: vec![],
        gen_adj: 0,
        number: 0,
    };
    let g = p.gen() as i32;
    // Talents exceptionnels rares (§32) : 1 sur 200 environ.
    let jump = if s.below(200) == 0 {
        15 + s.below(10) as i32
    } else {
        s.below(12) as i32
    };
    p.potential = (g + if age < 23 {
        4 + jump
    } else {
        s.below(3) as i32
    })
    .clamp(g, 95) as u8;
    p
}

pub fn wage_for(gen: u8, level: u8) -> i64 {
    let g = gen as f64;
    let base = ((g - 35.0).max(1.0) / 10.0).exp() * 400.0 * 100.0;
    round_eur((base * [0.0, 1.9, 1.4, 0.75, 0.3, 0.18, 0.12, 0.08, 0.055, 0.045][level as usize]) as i64)
}

/// Facteur de division : une valeur ou un salaire s'applique à l'échelle du club.
pub const LEVEL_VALUE: [f64; 10] = [0.0, 1.15, 1.0, 0.8, 0.6, 0.45, 0.33, 0.24, 0.17, 0.12];

/// Salaire hebdomadaire (centimes) d'un joueur donné dans un club donné (D-46, provisoire) :
/// GEN, potentiel, âge, notoriété, statut dans l'effectif (rang parmi les joueurs de son poste), contrat.
pub fn wage_quote(p: &Player, level: u8, rep: u8, day: WorldDay, rank_in_squad: usize, years: i32) -> i64 {
    let base = wage_for(p.gen(), level) as f64;
    let age = p.age(day) as f64;
    let pot = (p.potential as f64 - p.gen() as f64).max(0.0);
    let young = if age < 23.0 { 1.0 + pot / 60.0 } else { 1.0 };
    let old = if age > 32.0 { 0.85 } else { 1.0 };
    let star = 1.0 + (p.fame() - 60.0).max(0.0) / 100.0 * 1.5;
    let status = match rank_in_squad { 0..=10 => 1.0, 11..=17 => 0.8, _ => 0.6 };
    let club = 0.8 + rep as f64 / 250.0;
    let term = 1.0 + (years.clamp(1, 6) - 3) as f64 * 0.02;
    round_eur((base * young * old * star * status * club * term) as i64)
}

/// Prix demandé par le club vendeur : valeur × contexte (joueur clé, jeune talent, situation, contrat).
pub fn asking_price(value: i64, key: bool, young_talent: bool, seller_rich: bool, years_left: i32, buyer_rich: bool) -> i64 {
    let mut k: f64 = 1.0;
    if key { k += 0.30; }
    if young_talent { k += 0.15; }
    if seller_rich { k += 0.10; }
    if buyer_rich { k += 0.08; }
    if years_left <= 0 { k -= 0.6; } else if years_left == 1 { k -= 0.25; }
    round_eur((value as f64 * k.max(0.2)) as i64)
}

/// Répartition des postes d'un effectif de 25 (deux avant-centres, quatre ailiers, trois milieux défensifs…).
pub const SQUAD_POS: [Pos; 25] = crate::foreign::BALANCED;

pub struct Built {
    pub clubs: Vec<Club>,
    pub players: Vec<Player>,
    pub unattached_official: usize,
    pub missing_controlled: Vec<String>,
}

pub fn build(
    seed: u64,
    pyramid: &Pyramid,
    init_clubs: &[InitClub],
    init_players: &[InitPlayer],
    year: i32,
    kings: bool,
) -> Built {
    let mut s = WorldSeed(seed).stream("generation/world");
    let mut clubs: Vec<Club> = vec![];
    for d in &pyramid.divisions {
        for g in &d.groups {
            let given: Vec<&InitClub> = init_clubs
                .iter()
                .filter(|c| c.division == d.id && c.group == g.letter)
                .collect();
            for i in 0..g.size as usize {
                let lvl = d.level;
                let (uid, name, city, stadium, capacity, colors, coach, prov) = match given.get(i) {
                    Some(c) => {
                        let city = c.city.clone().unwrap_or_else(|| names::city(&mut s));
                        (
                            c.uid.clone(),
                            c.name.clone().unwrap_or_else(|| format!("Club {}", c.uid)),
                            city.clone(),
                            c.stadium
                                .clone()
                                .unwrap_or_else(|| format!("Stade de {city}")),
                            c.capacity.unwrap_or(params::generated_capacity(lvl)),
                            c.colors.clone().unwrap_or_else(|| names::colors(&mut s)),
                            c.coach.clone(),
                            Provenance::Official,
                        )
                    }
                    None => {
                        let city = names::city(&mut s);
                        let cap = params::generated_capacity(lvl) / 2
                            + s.below(params::generated_capacity(lvl) as u64) as u32;
                        (
                            format!("GEN-{}-{}-{:02}", d.id, g.letter, i + 1),
                            names::club_name(&mut s, &city),
                            city.clone(),
                            format!("Stade de {city}"),
                            cap,
                            names::colors(&mut s),
                            None,
                            Provenance::Generated,
                        )
                    }
                };
                let rep = (100 - lvl as i32 * 9 + s.below(10) as i32).clamp(5, 99) as u8;
                let controlled = CONTROLLED.iter().any(|n| {
                    fws_rules::pyramid::normalize(n) == fws_rules::pyramid::normalize(&name)
                });
                clubs.push(Club {
                    uid,
                    name,
                    division: d.id.clone(),
                    group: g.letter.clone(),
                    city,
                    stadium,
                    capacity,
                    colors,
                    reputation: rep,
                    balance: params::tv_monthly(lvl) * 16,
                    controlled,
                    coach: Coach {
                        name: coach.clone().unwrap_or_else(|| names::person(&mut s)),
                        quality: (params::generated_level_gen(lvl) + s.below(15) as i32 - 5)
                            .clamp(20, 95) as u8,
                        provenance: if coach.is_some() {
                            Provenance::Official
                        } else {
                            Provenance::Generated
                        },
                    },
                    provenance: prov,
                    points_penalty: 0,
                    transfer_ban_until: 0,
                    formation: crate::model::default_formation(),
                    licence: true,
                    country: "MIR".into(),
                    gen_range: None,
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
        }
    }
    let missing_controlled = CONTROLLED
        .iter()
        .filter(|n| {
            !clubs.iter().any(|c| {
                c.controlled
                    && fws_rules::pyramid::normalize(&c.name) == fws_rules::pyramid::normalize(n)
            })
        })
        .map(|s| s.to_string())
        .collect();

    let mut players: Vec<Player> = vec![];
    let mut unattached = 0;
    for ip in init_players {
        let Some(ci) = ip
            .club_uid
            .as_ref()
            .and_then(|u| clubs.iter().position(|c| &c.uid == u))
        else {
            unattached += 1;
            continue;
        };
        let pos = ip.pos.as_deref().and_then(Pos::parse).unwrap_or(Pos::MC);
        let birth = ip
            .birth
            .as_deref()
            .and_then(|b| {
                let v: Vec<i32> = b.split('-').filter_map(|x| x.parse().ok()).collect();
                (v.len() == 3).then(|| (v[0], v[1] as u8, v[2] as u8))
            })
            .unwrap_or((year - 25, 1, 1));
        let lvl = level_of(pyramid, &clubs[ci].division);
        let attrs = ip
            .attrs
            .unwrap_or_else(|| gen_attrs(&mut s, pos, ip.gen.unwrap_or(60) as i32));
        let mut p = Player {
            uid: ip.uid.clone(),
            name: ip.name.clone(),
            birth,
            nationality: ip.nationality.clone().unwrap_or_default(),
            pos,
            attrs,
            potential: 0,
            club: Some(ci),
            contract_end_year: year + 1 + s.below(4) as i32,
            wage: 0,
            form: 0,
            morale: 10,
            fatigue: 0,
            injured_until: 0,
            suspended: 0,
            provenance: Provenance::Official,
            retired: false,
            stats: Default::default(),
            team: 0,
            career_goals: 0,
            career_apps: 0,
            edited: false,
            profile: String::new(),
            alt: vec![],
            caps: (0, 0),
            caps_season: (0, 0),
            start: (0, 0),
            spells: vec![],
            at_arrival: (0, 0, 0),
            titles: vec![],
            pos_changes: vec![],
            gen_adj: 0,
            number: 0,
        };
        // Le GEN fourni est conservé tel quel, même s'il diffère de celui que donnent les attributs (V0.12).
        if let Some(g) = ip.gen {
            p.gen_adj = (g as i32 - p.gen() as i32) as i8;
        }
        p.potential = ip.potential.unwrap_or(p.gen()).max(p.gen());
        p.wage = wage_for(p.gen(), lvl);
        players.push(p);
    }
    crate::kings::place(&mut s, kings, &clubs, &mut players, year);
    // Compléter chaque effectif jusqu'à 25 selon les besoins de poste.
    for ci in 0..clubs.len() {
        let lvl = level_of(pyramid, &clubs[ci].division);
        let mut have: Vec<Pos> = players
            .iter()
            .filter(|p| p.club == Some(ci))
            .map(|p| p.pos)
            .collect();
        let mut n = 0;
        if have.len() >= 18 && players.iter().any(|p| p.club == Some(ci) && p.uid.starts_with(crate::kings::PREFIX)) {
            continue; // l'effectif fourni est complet : aucun joueur ajouté
        }
        for pos in SQUAD_POS {
            if let Some(k) = have.iter().position(|&h| h == pos).or_else(|| have.iter().position(|&h| h.line() == pos.line())) {
                have.remove(k);
                continue;
            }
            if players.iter().filter(|p| p.club == Some(ci)).count() >= params::SQUAD_SIZE {
                break;
            }
            n += 1;
            let mut p = generated_player(
                &mut s,
                format!("GENP-{}-{n:02}", clubs[ci].uid),
                pos,
                params::generated_level_gen(lvl),
                year,
                Some(ci),
                false,
            );
            p.wage = wage_for(p.gen(), lvl);
            players.push(p);
        }
    }
    // Carrières individuelles (§26) : créées si absentes des données, comme jeunes de l'académie d'Impérial.
    let imperial = clubs
        .iter()
        .position(|c| c.controlled && fws_rules::pyramid::normalize(&c.name) == "imperial")
        .unwrap_or(0);
    for (k, name) in CAREERS.iter().enumerate() {
        if players.iter().any(|p| p.name == *name) {
            continue;
        }
        let pos = [Pos::MOC, Pos::DC, Pos::BU][k];
        let mut p = generated_player(
            &mut s,
            format!("CAREER-{}", k + 1),
            pos,
            66,
            year,
            Some(imperial),
            true,
        );
        p.name = name.to_string();
        p.potential = p.potential.max(85);
        p.wage = wage_for(p.gen(), 1);
        players.push(p);
    }
    Built {
        clubs,
        players,
        unattached_official: unattached,
        missing_controlled,
    }
}
