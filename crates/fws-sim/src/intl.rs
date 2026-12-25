//! Compétitions de sélections (V0.10) : Euro et ses qualifications, Ligue des Nations, Coupe du Monde et ses qualifications,
//! Copa América, Coupe d'Afrique des Nations, matchs amicaux. Les effectifs viennent des joueurs de la base selon leur nationalité ;
//! les pays trop peu représentés sont complétés par des joueurs générés, marqués comme tels.
//! Formats et niveaux des pays : PROVISOIRES.

use crate::foreign;
use crate::generate;
use crate::model::*;
use crate::schedule::{double_round_robin, season_dates};
use crate::world::World;
use fws_core::WorldDay;
use fws_rng::WorldSeed;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Nation {
    pub code: String,
    pub name: String,
    /// 0 Europe, 1 Amériques, 2 Afrique, 3 Asie-Océanie.
    pub conf: u8,
    /// Entrée « équipe nationale » dans la liste des clubs.
    pub club: ClubIdx,
    pub callups: Vec<PlayerIdx>,
    /// Points du classement mondial (type Elo).
    pub points: i32,
    /// Division de Ligue des Nations : 0 A, 1 B, 2 C.
    pub league: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntlComp {
    pub key: String,
    pub name: String,
    pub season: i32,
    pub groups: Vec<Vec<ClubIdx>>,
    /// 0 groupes, 1 barrages, puis nombre d'équipes en lice (16, 8, 4, 2), 99 terminé.
    pub stage: u8,
    pub qualified: Vec<ClubIdx>,
    /// Équipes en lice dans l'ordre du tableau.
    pub alive: Vec<ClubIdx>,
    pub winner: Option<ClubIdx>,
    pub runner_up: Option<ClubIdx>,
    /// Phase finale (listes verrouillées pendant l'épreuve).
    pub finals: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntlRecord {
    pub season: i32,
    pub comp: String,
    pub winner: String,
    pub runner_up: String,
    pub score: String,
    pub scorer: String,
}

pub const CONFS: [&str; 4] = ["Europe", "Amériques", "Afrique", "Asie-Océanie"];
pub const NONE: u8 = 255;

/// (pays, code, confédération, langue des noms, GEN de base des joueurs générés)
const NATIONS: [(&str, &str, u8, &str, i32); 80] = [
    ("Miréva", "MRV", 0, "fr", 75), ("France", "FRA", 0, "fr", 78), ("Espagne", "ESP", 0, "es", 78), ("Angleterre", "ENG", 0, "en", 78), ("Allemagne", "GER", 0, "de", 77),
    ("Italie", "ITA", 0, "it", 76), ("Portugal", "POR", 0, "pt", 76), ("Pays-Bas", "NED", 0, "nl", 75), ("Belgique", "BEL", 0, "nl", 74), ("Croatie", "CRO", 0, "yu", 73),
    ("Danemark", "DEN", 0, "sc", 72), ("Turquie", "TUR", 0, "tr", 72), ("Serbie", "SRB", 0, "yu", 71), ("Suisse", "SUI", 0, "de", 71), ("Autriche", "AUT", 0, "de", 71),
    ("Suède", "SWE", 0, "sc", 70), ("Norvège", "NOR", 0, "sc", 71), ("Pologne", "POL", 0, "pl", 70), ("Ukraine", "UKR", 0, "uk", 70), ("République tchèque", "CZE", 0, "cz", 69),
    ("Écosse", "SCO", 0, "en", 69), ("Hongrie", "HUN", 0, "hu", 68), ("Grèce", "GRE", 0, "gr", 68), ("Roumanie", "ROU", 0, "ro", 67), ("Irlande", "IRL", 0, "en", 67),
    ("Pays de Galles", "WAL", 0, "en", 67), ("Slovaquie", "SVK", 0, "cz", 66), ("Slovénie", "SVN", 0, "yu", 66), ("Finlande", "FIN", 0, "fi", 63), ("Islande", "ISL", 0, "is", 63),
    ("Albanie", "ALB", 0, "al", 65), ("Bosnie-Herzégovine", "BIH", 0, "yu", 65), ("Géorgie", "GEO", 0, "ge", 65), ("Bulgarie", "BUL", 0, "bg", 62), ("Irlande du Nord", "NIR", 0, "en", 62),
    ("Monténégro", "MNE", 0, "yu", 62), ("Macédoine du Nord", "MKD", 0, "yu", 62), ("Luxembourg", "LUX", 0, "fr", 59), ("Lituanie", "LTU", 0, "lt", 57), ("Chypre", "CYP", 0, "gr", 58),
    ("Brésil", "BRA", 1, "pt", 78), ("Argentine", "ARG", 1, "es", 78), ("Uruguay", "URU", 1, "es", 74), ("Colombie", "COL", 1, "es", 74), ("Équateur", "ECU", 1, "es", 72), ("Chili", "CHI", 1, "es", 68),
    ("Paraguay", "PAR", 1, "es", 69), ("Pérou", "PER", 1, "es", 67), ("Venezuela", "VEN", 1, "es", 67), ("Bolivie", "BOL", 1, "es", 62), ("Mexique", "MEX", 1, "es", 71), ("États-Unis", "USA", 1, "en", 71),
    ("Canada", "CAN", 1, "en", 69), ("Costa Rica", "CRC", 1, "es", 65), ("Panama", "PAN", 1, "es", 64), ("Jamaïque", "JAM", 1, "en", 64),
    ("Maroc", "MAR", 2, "ar", 74), ("Sénégal", "SEN", 2, "af", 73), ("Côte d'Ivoire", "CIV", 2, "af", 72), ("Algérie", "ALG", 2, "ar", 71), ("Cameroun", "CMR", 2, "af", 70), ("Nigeria", "NGA", 2, "af", 72),
    ("Égypte", "EGY", 2, "ar", 70), ("Ghana", "GHA", 2, "af", 69), ("Mali", "MLI", 2, "af", 68), ("Tunisie", "TUN", 2, "ar", 67), ("Afrique du Sud", "RSA", 2, "af", 66), ("RD Congo", "COD", 2, "af", 67),
    ("Burkina Faso", "BFA", 2, "af", 65), ("Guinée", "GUI", 2, "af", 65), ("Cap-Vert", "CPV", 2, "pt", 63), ("Gabon", "GAB", 2, "af", 63),
    ("Japon", "JPN", 3, "jp", 72), ("Corée du Sud", "KOR", 3, "kr", 71), ("Iran", "IRN", 3, "ir", 69), ("Australie", "AUS", 3, "en", 68), ("Arabie saoudite", "KSA", 3, "ar", 66), ("Qatar", "QAT", 3, "ar", 64),
    ("Ouzbékistan", "UZB", 3, "ir", 65), ("Nouvelle-Zélande", "NZL", 3, "en", 61),
];

/// Liste type d'une sélection : 25 joueurs.
const QUOTA: [(Pos, usize); 10] = [(Pos::G, 3), (Pos::DC, 4), (Pos::DD, 2), (Pos::DG, 2), (Pos::MDC, 2), (Pos::MC, 3), (Pos::MOC, 2), (Pos::AD, 2), (Pos::AG, 2), (Pos::BU, 3)];

fn norm(s: &str) -> String {
    fws_rules::pyramid::normalize(s)
}

impl World {
    pub fn nation_of(&self, c: ClubIdx) -> Option<usize> {
        self.nations.iter().position(|n| n.club == c)
    }

    /// Joueurs sélectionnables d'un pays.
    pub fn eligible(&self, n: usize) -> Vec<PlayerIdx> {
        let key = norm(&self.nations[n].name);
        (0..self.players.len()).filter(|&p| !self.players[p].retired && self.players[p].team == 0 && norm(&self.players[p].nationality) == key).collect()
    }

    fn eligible_all(&self) -> Vec<Vec<PlayerIdx>> {
        let idx: BTreeMap<String, usize> = self.nations.iter().enumerate().map(|(i, n)| (norm(&n.name), i)).collect();
        let mut cache: BTreeMap<&str, Option<usize>> = BTreeMap::new();
        let mut v = vec![vec![]; self.nations.len()];
        for (i, p) in self.players.iter().enumerate() {
            if p.retired || p.team != 0 {
                continue;
            }
            if let Some(n) = *cache.entry(&p.nationality).or_insert_with(|| idx.get(&norm(&p.nationality)).copied()) {
                v[n].push(i);
            }
        }
        v
    }

    /// Meilleure liste possible : quotas par poste, puis meilleurs restants.
    fn best_list(&self, elig: &[PlayerIdx]) -> Vec<PlayerIdx> {
        let day = self.day;
        let mut v: Vec<PlayerIdx> = elig.iter().copied().filter(|&p| self.players[p].injured_until <= day + 3).collect();
        v.sort_by_key(|&p| (std::cmp::Reverse(self.players[p].gen() as i32 * 4 + self.players[p].form as i32 / 2), self.players[p].uid.clone()));
        let mut out: Vec<PlayerIdx> = vec![];
        for (pos, n) in QUOTA {
            out.extend(v.iter().copied().filter(|&p| self.players[p].pos == pos).take(n));
        }
        for &p in &v {
            if out.len() >= 25 {
                break;
            }
            if !out.contains(&p) && self.players[p].pos != Pos::G {
                out.push(p);
            }
        }
        out
    }

    /// Crée les équipes nationales et complète les pays trop peu représentés.
    pub fn init_nations(&mut self) {
        if !self.nations.is_empty() {
            return;
        }
        for (name, code, conf, _, _) in NATIONS {
            let club = self.clubs.len();
            let mut c = foreign::shell(format!("NAT-{code}"), name.into(), "NAT", name, format!("Stade national ({name})"), 60_000, 70, KIND_NATION);
            c.coach.name = "Sélectionneur".into();
            self.clubs.push(c);
            self.nations.push(Nation { code: code.into(), name: name.into(), conf, club, callups: vec![], points: 0, league: 0 });
        }
        for (n, (_, code, _, lang, _)) in NATIONS.iter().enumerate() {
            let mut rng = WorldSeed(self.seed).stream(&format!("nation-coach/{code}"));
            self.clubs[self.nations[n].club].coach.name = foreign::person(&mut rng, lang);
        }
        self.fill_nations(false);
        let elig = self.eligible_all();
        for n in 0..self.nations.len() {
            let list = self.best_list(&elig[n]);
            let mut g: Vec<i32> = list.iter().map(|&p| self.players[p].gen() as i32).collect();
            g.sort_unstable_by(|a, b| b.cmp(a));
            let avg = g.iter().take(16).sum::<i32>() / g.len().clamp(1, 16) as i32;
            self.nations[n].points = avg * 20;
            self.nations[n].callups = list;
            let c = self.nations[n].club;
            self.clubs[c].reputation = avg.clamp(5, 99) as u8;
            self.clubs[c].coach.quality = avg.clamp(30, 90) as u8;
        }
        // Divisions de la Ligue des Nations : 16 équipes en A, 16 en B, 8 en C.
        let eu = self.ranked(Some(0));
        for (i, n) in eu.into_iter().enumerate() {
            self.nations[n].league = if i < 16 { 0 } else if i < 32 { 1 } else { 2 };
        }
    }

    /// Complète chaque pays pour que tous les postes soient couverts à un niveau crédible (chaque saison, des jeunes).
    pub(crate) fn fill_nations(&mut self, young: bool) {
        if self.nations.is_empty() {
            return;
        }
        let elig = self.eligible_all();
        for (n, (name, code, _, lang, base)) in NATIONS.iter().enumerate() {
            let mut rng = WorldSeed(self.seed).stream(&format!("nation/{code}/{}", if young { self.season } else { 0 }));
            let mut pool: Option<ClubIdx> = self.clubs.iter().position(|c| c.kind == KIND_POOL && c.country == *code);
            for (pos, q) in QUOTA {
                let have = elig[n].iter().filter(|&&p| self.players[p].pos == pos && self.players[p].gen() as i32 >= base - 8).count();
                for k in have..q {
                    let club = *pool.get_or_insert_with(|| {
                        let mut c = foreign::shell(format!("POOL-{code}"), format!("Championnat national ({name})"), code, name, "Stades du pays".into(), 20_000, (*base).clamp(40, 80) as u8, KIND_POOL);
                        c.gen_range = Some(((*base - 5) as u8, (*base + 8) as u8));
                        self.clubs.push(c);
                        self.clubs.len() - 1
                    });
                    let mut p = generate::generated_player(&mut rng, format!("NATP{}-{code}-{}-{k}", self.season, pos.label()), pos, *base, self.season, Some(club), false);
                    p.name = foreign::person(&mut rng, lang);
                    p.nationality = (*name).into();
                    p.wage = generate::wage_for(p.gen(), 3);
                    if young {
                        p.birth.0 = self.season - 18 - rng.below(5) as i32;
                        p.potential = p.potential.max((p.gen() + 6).min(92));
                    }
                    // Joueurs de complément : jamais au-dessus des vedettes des clubs.
                    let top = base + 6;
                    while p.gen() as i32 > top {
                        for a in p.attrs.iter_mut() {
                            *a = a.saturating_sub(1);
                        }
                    }
                    p.potential = p.potential.clamp(p.gen(), (base + 9).max(p.gen() as i32) as u8);
                    let p = self.with_profile(p);
                    self.players.push(p);
                }
            }
        }
    }

    /// Nations classées par points (d'une confédération ou de toutes).
    pub fn ranked(&self, conf: Option<u8>) -> Vec<usize> {
        let mut v: Vec<usize> = (0..self.nations.len()).filter(|&n| conf.is_none_or(|c| self.nations[n].conf == c)).collect();
        v.sort_by_key(|&n| (std::cmp::Reverse(self.nations[n].points), n));
        v
    }

    pub fn welcome_nation(&mut self, c: ClubIdx) {
        let Some(n) = self.nation_of(c) else { return };
        let name = self.nations[n].name.clone();
        let next = self.next_match_day(c).map(|d| WorldDay(d).to_civil().to_string()).unwrap_or_else(|| "à venir".into());
        self.send_mail(&["national_coach"], Some(c), "Sélection", &format!("Vous êtes sélectionneur : {name}"), &format!("Une première liste de {} joueurs a été établie par votre adjoint. Modifiez-la librement avant chaque rassemblement. Prochain match : {next}.", self.nations[n].callups.len()), vec![crate::deals::MailAct { label: "Ouvrir la sélection".into(), kind: "page".into(), arg: "selections".into() }]);
    }

    /// Phase finale en cours pour cette sélection : la liste est verrouillée.
    pub fn list_locked(&self, c: ClubIdx) -> bool {
        self.intl.iter().any(|x| x.finals && x.stage != 99 && x.qualified.contains(&c) && self.fixtures.iter().any(|f| matches!(&f.comp, Competition::Intl { key, .. } if *key == x.key) && f.result.is_some()))
    }

    pub fn call_up(&mut self, c: ClubIdx, p: PlayerIdx) -> Result<String, String> {
        let n = self.nation_of(c).ok_or("sélection inconnue")?;
        if norm(&self.players[p].nationality) != norm(&self.nations[n].name) || self.players[p].retired || self.players[p].team != 0 {
            return Err("ce joueur n'est pas sélectionnable pour ce pays".into());
        }
        if self.nations[n].callups.contains(&p) {
            return Err("joueur déjà convoqué".into());
        }
        if self.nations[n].callups.len() >= 26 {
            return Err("26 joueurs au plus : retirez d'abord un joueur".into());
        }
        if self.list_locked(c) && self.nations[n].callups.iter().filter(|&&q| self.players[q].injured_until <= self.day).count() >= 23 {
            return Err("liste verrouillée pendant la phase finale (remplacement possible seulement sur blessure)".into());
        }
        self.nations[n].callups.push(p);
        Ok(format!("{} est convoqué.", self.players[p].name))
    }

    pub fn drop_callup(&mut self, c: ClubIdx, p: PlayerIdx) -> Result<String, String> {
        let n = self.nation_of(c).ok_or("sélection inconnue")?;
        if self.list_locked(c) && self.players[p].injured_until <= self.day {
            return Err("liste verrouillée pendant la phase finale : seul un joueur blessé peut être remplacé".into());
        }
        self.nations[n].callups.retain(|&q| q != p);
        Ok(format!("{} n'est plus convoqué.", self.players[p].name))
    }

    pub fn auto_callups(&mut self, c: ClubIdx) -> Result<String, String> {
        let n = self.nation_of(c).ok_or("sélection inconnue")?;
        if self.list_locked(c) {
            return Err("liste verrouillée pendant la phase finale".into());
        }
        let e = self.eligible(n);
        self.nations[n].callups = self.best_list(&e);
        Ok(format!("Liste de {} joueurs établie par votre adjoint.", self.nations[n].callups.len()))
    }

    /// Avant un match : une liste incomplète est complétée d'office.
    pub(crate) fn ready_nation(&mut self, c: ClubIdx) {
        let Some(n) = self.nation_of(c) else { return };
        let players = &self.players;
        let day = self.day;
        self.nations[n].callups.retain(|&p| !players[p].retired);
        let ok = self.nations[n].callups.iter().filter(|&&p| self.players[p].injured_until <= day && self.players[p].suspended == 0);
        let (total, gk) = ok.fold((0, 0), |a, &p| (a.0 + 1, a.1 + (self.players[p].pos == Pos::G) as usize));
        if total >= 18 && gk >= 1 {
            return;
        }
        let e: Vec<PlayerIdx> = self.eligible(n);
        for p in self.best_list(&e) {
            let k = self.nations[n].callups.len();
            if !self.nations[n].callups.contains(&p) && self.players[p].suspended == 0 && (k < 23 || (gk == 0 && self.players[p].pos == Pos::G) || total < 14) {
                self.nations[n].callups.push(p);
            }
        }
        if self.clubs[c].controlled {
            self.send_mail(&["national_coach"], Some(c), "Sélection", "Liste complétée d'office", "Votre liste ne comptait pas assez de joueurs disponibles : votre adjoint l'a complétée avant le match.", vec![]);
        }
    }

    // ---------- Calendrier ----------

    #[allow(clippy::too_many_arguments)]
    fn intl_fixture(&mut self, day: i64, key: &str, name: &str, label: String, group: u8, round: u8, ko: bool, h: ClubIdx, a: ClubIdx) {
        self.add_fixture(day, Competition::Intl { key: key.into(), name: name.into(), label, group, round, ko }, h, a, None);
    }

    /// Répartit des équipes déjà classées en `k` groupes, par chapeaux.
    fn draw_groups(&mut self, key: &str, teams: &[ClubIdx], k: usize) -> Vec<Vec<ClubIdx>> {
        let mut rng = WorldSeed(self.seed).stream(&format!("intl/{}/{key}", self.season));
        let mut g = vec![vec![]; k];
        for pot in teams.chunks(k) {
            let mut o: Vec<usize> = (0..k).collect();
            rng.shuffle(&mut o);
            for (i, &t) in pot.iter().enumerate() {
                g[o[i]].push(t);
            }
        }
        g
    }

    fn by_points(&self, mut v: Vec<ClubIdx>) -> Vec<ClubIdx> {
        v.sort_by_key(|&c| (std::cmp::Reverse(self.nation_of(c).map(|n| self.nations[n].points).unwrap_or(0)), c));
        v
    }

    /// Phase de groupes : aller-retour sur les trois fenêtres d'automne, ou match simple pendant une phase finale.
    fn add_groups(&mut self, key: &str, name: &str, teams: Vec<ClubIdx>, k: usize, days: &[i64], finals: bool, letter: usize) -> Vec<Vec<ClubIdx>> {
        let sorted = self.by_points(teams);
        let groups = self.draw_groups(&format!("{key}{letter}"), &sorted, k);
        for (gi, g) in groups.iter().enumerate() {
            let id = (letter + gi) as u8;
            for (r, round) in double_round_robin(g.len()).into_iter().take(days.len()).enumerate() {
                for (h, a) in round {
                    self.intl_fixture(days[r], key, name, format!("groupe {} · J{}", (b'A' + id) as char, r + 1), id, r as u8 + 1, false, g[h], g[a]);
                }
            }
        }
        let _ = finals;
        groups
    }

    fn new_comp(&mut self, key: &str, name: &str, groups: Vec<Vec<ClubIdx>>, finals: bool) {
        let qualified = if finals { groups.iter().flatten().copied().collect() } else { vec![] };
        self.intl.push(IntlComp { key: key.into(), name: name.into(), season: self.season, groups, stage: 0, qualified, alive: vec![], winner: None, runner_up: None, finals });
    }

    /// Programme international de la saison (cycle de quatre ans : Euro, Ligue des Nations, Coupe du Monde, Ligue des Nations).
    pub fn intl_setup(&mut self) {
        self.intl.clear();
        self.comp_goals.retain(|g| !g.0.starts_with("intl"));
        if self.nations.is_empty() {
            return;
        }
        let win = season_dates(self.season).windows;
        let autumn: Vec<i64> = win[..3].iter().flat_map(|w| [w.0, w.1]).collect();
        let of = |w: &World, conf: u8| -> Vec<ClubIdx> { w.ranked(Some(conf)).into_iter().map(|n| w.nations[n].club).collect() };
        let eu = of(self, 0);
        match (self.season - 2027).rem_euclid(4) {
            0 => {
                let g = self.add_groups("qeuro", "Qualifications Euro", eu, 10, &autumn, false, 0);
                self.new_comp("qeuro", "Qualifications Euro", g, false);
            }
            2 => {
                for (key, name, conf, k) in [("qcdm-eur", "Qualifications Coupe du Monde (Europe)", 0u8, 10usize), ("qcdm-ame", "Qualifications Coupe du Monde (Amériques)", 1, 4), ("qcdm-afr", "Qualifications Coupe du Monde (Afrique)", 2, 4), ("qcdm-asi", "Qualifications Coupe du Monde (Asie-Océanie)", 3, 2)] {
                    let t = of(self, conf);
                    let g = self.add_groups(key, name, t, k, &autumn, false, 0);
                    self.new_comp(key, name, g, false);
                }
            }
            _ => {
                let mut groups = vec![];
                for (lg, k) in [(0u8, 4usize), (1, 4), (2, 2)] {
                    let t: Vec<ClubIdx> = eu.iter().copied().filter(|&c| self.nations[self.nation_of(c).unwrap()].league == lg).collect();
                    let at = groups.len();
                    groups.extend(self.add_groups("ldn", "Ligue des Nations", t, k, &autumn, false, at));
                }
                self.new_comp("ldn", "Ligue des Nations", groups, false);
            }
        }
        self.friendlies(&autumn);
        self.news("Compétitions", "Le calendrier des sélections est connu", &self.intl.iter().map(|c| c.name.clone()).collect::<Vec<_>>().join(" · "));
    }

    /// Matchs amicaux pour les sélections libres aux dates données.
    fn friendlies(&mut self, days: &[i64]) {
        for &d in days {
            let busy: std::collections::BTreeSet<ClubIdx> = self.fixtures.iter().filter(|f| f.day == d).flat_map(|f| [f.home, f.away]).collect();
            let mut idle: Vec<ClubIdx> = self.ranked(None).into_iter().map(|n| self.nations[n].club).filter(|c| !busy.contains(c)).collect();
            let mut rng = WorldSeed(self.seed).stream(&format!("friendly/{d}"));
            for b in idle.chunks_mut(8) {
                rng.shuffle(b);
            }
            for p in idle.chunks(2).filter(|p| p.len() == 2) {
                self.intl_fixture(d, "amical", "Match amical", "sélections".into(), NONE, 0, false, p[0], p[1]);
            }
        }
    }

    pub fn intl_table(&self, key: &str, group: u8) -> Vec<StandingRow> {
        let Some(teams) = self.intl.iter().find(|c| c.key == key).and_then(|c| c.groups.get(group as usize)) else { return vec![] };
        let mut rows: Vec<StandingRow> = teams.iter().map(|&c| StandingRow { club: c, ..Default::default() }).collect();
        for f in &self.fixtures {
            let (Competition::Intl { key: k, group: g, .. }, Some(r)) = (&f.comp, &f.result) else { continue };
            if k != key || *g != group {
                continue;
            }
            for (c, gf, ga) in [(f.home, r.hg, r.ag), (f.away, r.ag, r.hg)] {
                if let Some(x) = rows.iter_mut().find(|x| x.club == c) {
                    x.played += 1;
                    x.gf += gf as u16;
                    x.ga += ga as u16;
                    match gf.cmp(&ga) {
                        std::cmp::Ordering::Greater => { x.won += 1; x.points += 3 }
                        std::cmp::Ordering::Equal => { x.drawn += 1; x.points += 1 }
                        _ => x.lost += 1,
                    }
                }
            }
        }
        rows.sort_by_key(|r| (std::cmp::Reverse((r.points, r.gf as i32 - r.ga as i32, r.gf)), r.club));
        rows
    }

    /// Équipes classées à la place `place` de chaque groupe, de la meilleure à la moins bonne.
    fn placed(&self, key: &str, groups: std::ops::Range<usize>, place: usize) -> Vec<ClubIdx> {
        let mut v: Vec<StandingRow> = groups.filter_map(|g| self.intl_table(key, g as u8).into_iter().nth(place)).collect();
        v.sort_by_key(|r| (std::cmp::Reverse((r.points, r.gf as i32 - r.ga as i32, r.gf)), r.club));
        v.into_iter().map(|r| r.club).collect()
    }

    fn intl_done(&self, key: &str) -> bool {
        self.fixtures.iter().filter(|f| matches!(&f.comp, Competition::Intl { key: k, .. } if k == key)).all(|f| f.result.is_some())
    }

    fn ko_name(n: u8) -> &'static str {
        match n { 16 => "huitièmes de finale", 8 => "quarts de finale", 4 => "demi-finales", 2 => "finale", _ => "barrages" }
    }

    fn add_round(&mut self, i: usize, day: i64) {
        let (key, name, alive) = (self.intl[i].key.clone(), self.intl[i].name.clone(), self.intl[i].alive.clone());
        let n = alive.len() as u8;
        for p in alive.chunks(2).filter(|p| p.len() == 2) {
            self.intl_fixture(day, &key, &name, Self::ko_name(n).into(), NONE, n, true, p[0], p[1]);
        }
        self.intl[i].stage = n;
    }

    /// Place des têtes de série dans un tableau, en évitant un premier tour entre équipes du même groupe.
    fn bracket(&self, i: usize, seeds: Vec<ClubIdx>) -> Vec<ClubIdx> {
        let n = seeds.len();
        let grp = |c: ClubIdx| self.intl[i].groups.iter().position(|g| g.contains(&c));
        let mut low: Vec<ClubIdx> = seeds[n / 2..].iter().rev().copied().collect();
        for a in 0..n / 2 {
            if grp(seeds[a]) == grp(low[a]) {
                if let Some(b) = (0..n / 2).find(|&b| b != a && grp(seeds[a]) != grp(low[b]) && grp(seeds[b]) != grp(low[a])) {
                    low.swap(a, b);
                }
            }
        }
        let order: &[usize] = match n { 16 => &[0, 7, 3, 4, 1, 6, 2, 5], 8 => &[0, 3, 1, 2], 4 => &[0, 1], _ => &[0] };
        order.iter().flat_map(|&a| [seeds[a], low[a]]).collect()
    }

    fn ko_winners(&self, key: &str, round: u8) -> Vec<(ClubIdx, ClubIdx, String)> {
        self.fixtures.iter().filter_map(|f| match (&f.comp, &f.result) {
            (Competition::Intl { key: k, round: r, ko: true, .. }, Some(res)) if k == key && *r == round => {
                let home = res.hg > res.ag || (res.hg == res.ag && res.pens.is_some_and(|(a, b)| a > b));
                let sc = format!("{}-{}{}", res.hg, res.ag, res.pens.map(|(a, b)| format!(" ({a}-{b} t.a.b.)")).unwrap_or_default());
                Some(if home { (f.home, f.away, sc) } else { (f.away, f.home, sc) })
            }
            _ => None,
        }).collect()
    }

    /// Chaque soir : convocations, passage aux tours suivants, tirages des phases finales.
    pub(crate) fn intl_tick(&mut self) {
        if self.nations.is_empty() || self.intl.is_empty() {
            return;
        }
        let d = self.day;
        let dates = season_dates(self.season);
        let t0 = dates.intl_final;
        let final_draw = dates.windows[3].1 + 7;
        // Listes : huit jours avant chaque rassemblement.
        if dates.windows.iter().any(|w| w.0 - 8 == d) || t0 - 8 == d {
            let e = self.eligible_all();
            for n in 0..self.nations.len() {
                let c = self.nations[n].club;
                if self.clubs[c].controlled {
                    if self.next_match_day(c).is_some_and(|x| x <= d + 12) {
                        self.send_mail(&["national_coach"], Some(c), "Sélection", "Rassemblement dans huit jours", "Vérifiez votre liste et votre composition avant les prochains matchs.", vec![crate::deals::MailAct { label: "Ouvrir la sélection".into(), kind: "page".into(), arg: "selections".into() }]);
                    }
                } else {
                    self.nations[n].callups = self.best_list(&e[n]);
                }
            }
        }
        for i in 0..self.intl.len() {
            let (key, stage, finals) = (self.intl[i].key.clone(), self.intl[i].stage, self.intl[i].finals);
            if stage == 99 || !self.intl_done(&key) {
                continue;
            }
            let ng = self.intl[i].groups.len();
            if stage == 0 && !finals {
                let (direct, po): (Vec<ClubIdx>, Vec<ClubIdx>) = match key.as_str() {
                    "qeuro" => ([self.placed(&key, 0..ng, 0), self.placed(&key, 0..ng, 1)].concat(), self.placed(&key, 0..ng, 2)[..8].to_vec()),
                    "qcdm-eur" => (self.placed(&key, 0..ng, 0), self.placed(&key, 0..ng, 1)[..8].to_vec()),
                    "qcdm-afr" => ([self.placed(&key, 0..ng, 0), self.placed(&key, 0..ng, 1)[..2].to_vec()].concat(), vec![]),
                    "ldn" => (self.placed(&key, 0..4, 0), vec![]),
                    _ => ([self.placed(&key, 0..ng, 0), self.placed(&key, 0..ng, 1)].concat(), vec![]),
                };
                self.intl[i].qualified = direct.clone();
                let name = self.intl[i].name.clone();
                if key == "ldn" {
                    self.nations_league_moves();
                    let seeds = self.by_points(direct);
                    self.intl[i].alive = vec![seeds[0], seeds[3], seeds[1], seeds[2]];
                    self.add_round(i, t0);
                    self.news("Compétitions", "Ligue des Nations : les demi-finalistes sont connus", "Les demi-finales et la finale se jouent en juin.");
                } else if po.is_empty() {
                    self.intl[i].stage = 99;
                    self.news("Compétitions", &format!("{name} : les qualifiés sont connus"), &self.names(&self.intl[i].qualified.clone()));
                } else {
                    // Barrages de mars : match simple, le mieux classé reçoit.
                    let day = dates.windows[3].0;
                    for k in 0..po.len() / 2 {
                        self.intl_fixture(day, &key, &name, "barrages".into(), NONE, 1, true, po[k], po[po.len() - 1 - k]);
                    }
                    self.intl[i].stage = 1;
                    self.news("Compétitions", &format!("{name} : les barrages sont connus"), &self.names(&po));
                }
            } else if stage == 1 {
                let w: Vec<ClubIdx> = self.ko_winners(&key, 1).into_iter().map(|x| x.0).collect();
                self.intl[i].qualified.extend(w);
                self.intl[i].stage = 99;
                let t = format!("{} : les qualifiés sont connus", self.intl[i].name);
                self.news("Compétitions", &t, &self.names(&self.intl[i].qualified.clone()));
            } else if stage == 0 {
                // Fin des groupes d'une phase finale.
                let mut seeds = [self.placed(&key, 0..ng, 0), self.placed(&key, 0..ng, 1)].concat();
                if ng == 6 {
                    seeds.extend(self.placed(&key, 0..ng, 2).into_iter().take(4));
                }
                self.intl[i].alive = self.bracket(i, seeds);
                self.add_round(i, d + 3);
            } else {
                let res = self.ko_winners(&key, stage);
                if stage == 2 {
                    let Some((w, l, sc)) = res.first().cloned() else { continue };
                    self.intl[i].winner = Some(w);
                    self.intl[i].runner_up = Some(l);
                    self.intl[i].stage = 99;
                    self.crown_nation(i, w, l, sc);
                } else {
                    self.intl[i].alive = res.into_iter().map(|x| x.0).collect();
                    self.add_round(i, d + 3);
                }
            }
        }
        if d == dates.windows[3].0 - 9 {
            self.friendlies(&[dates.windows[3].0, dates.windows[3].1]);
        }
        if d == final_draw {
            self.draw_finals(t0);
        }
    }

    fn names(&self, v: &[ClubIdx]) -> String {
        v.iter().map(|&c| self.clubs[c].name.clone()).collect::<Vec<_>>().join(", ")
    }

    fn draw_finals(&mut self, t0: i64) {
        let days = [t0, t0 + 3, t0 + 6];
        let mut finals: Vec<(&str, &str, Vec<ClubIdx>, usize)> = vec![];
        let q = |w: &World, k: &str| w.intl.iter().find(|c| c.key == k).map(|c| c.qualified.clone()).unwrap_or_default();
        let conf = |w: &World, c: u8| w.ranked(Some(c)).into_iter().map(|n| w.nations[n].club).collect::<Vec<_>>();
        match (self.season - 2027).rem_euclid(4) {
            0 => {
                finals.push(("euro", "Euro", q(self, "qeuro"), 6));
                finals.push(("copa", "Copa América", conf(self, 1), 4));
                finals.push(("can", "Coupe d'Afrique des Nations", conf(self, 2), 4));
            }
            2 => finals.push(("cdm", "Coupe du Monde", ["qcdm-eur", "qcdm-ame", "qcdm-afr", "qcdm-asi"].iter().flat_map(|k| q(self, k)).collect(), 8)),
            _ => {}
        }
        for (key, name, teams, k) in finals {
            if teams.len() != k * 4 {
                continue;
            }
            let g = self.add_groups(key, name, teams, k, &days, true, 0);
            self.new_comp(key, name, g, true);
            self.news("Compétitions", &format!("{name} : tirage de la phase finale"), &format!("{} équipes réparties en {k} groupes. Coup d'envoi le {}.", k * 4, WorldDay(t0).to_civil()));
        }
    }

    fn nations_league_moves(&mut self) {
        let last_a = self.placed("ldn", 0..4, 3);
        let up_b = self.placed("ldn", 4..8, 0);
        let last_b = self.placed("ldn", 4..8, 3);
        let up_c = [self.placed("ldn", 8..10, 0), self.placed("ldn", 8..10, 1)].concat();
        for (v, l) in [(last_a, 1u8), (up_b, 0), (last_b, 2), (up_c, 1)] {
            for c in v {
                let n = self.nation_of(c).unwrap();
                self.nations[n].league = l;
            }
        }
    }

    fn crown_nation(&mut self, i: usize, w: ClubIdx, l: ClubIdx, score: String) {
        let (key, name, season) = (self.intl[i].key.clone(), self.intl[i].name.clone(), self.season);
        let title = format!("{name} {}", season + 1);
        let (wn, ln) = (self.clubs[w].name.clone(), self.clubs[l].name.clone());
        self.clubs[w].honours.push((season, title.clone()));
        for p in self.squad(w) {
            self.players[p].titles.push((season, format!("{title} ({wn})")));
        }
        let gk = format!("intl-{key}");
        let scorer = self.comp_goals.iter().filter(|g| g.0 == gk).max_by_key(|g| (g.2, std::cmp::Reverse(g.1))).map(|g| format!("{} ({} buts)", self.players[g.1].name, g.2)).unwrap_or_default();
        self.intl_history.push(IntlRecord { season, comp: title.clone(), winner: wn.clone(), runner_up: ln.clone(), score: score.clone(), scorer });
        self.news("Compétitions", &format!("{wn} remporte la compétition : {title}"), &format!("Finale contre {ln}, score {score}."));
    }

    /// Classement mondial et compteurs de sélections après un match.
    pub(crate) fn intl_after(&mut self, f: &Fixture, hg: u8, ag: u8) {
        let Competition::Intl { key, .. } = &f.comp else { return };
        let (Some(a), Some(b)) = (self.nation_of(f.home), self.nation_of(f.away)) else { return };
        let k = match key.as_str() { "amical" => 12.0, "euro" | "cdm" | "copa" | "can" => 45.0, _ => 28.0 };
        let exp = 1.0 / (1.0 + 10f64.powf((self.nations[b].points - self.nations[a].points) as f64 / 400.0));
        let s = match hg.cmp(&ag) { std::cmp::Ordering::Greater => 1.0, std::cmp::Ordering::Equal => 0.5, _ => 0.0 };
        let delta = (k * (s - exp)).round() as i32;
        self.nations[a].points += delta;
        self.nations[b].points -= delta;
    }
}
