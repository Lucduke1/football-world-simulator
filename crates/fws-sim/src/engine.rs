//! Moteur de match : 90 minutes (plus prolongation et tirs au but si demandés), minute par minute.
//! Le résultat dépend des attributs des titulaires, du poste, de la forme, du moral, de la fatigue,
//! de l'entraîneur, de l'avantage du terrain et de la météo. Les événements produits alimentent la 2D.

use crate::model::*;
use crate::params;
use fws_rng::Stream;

pub struct Side<'a> {
    pub lineup: Vec<PlayerIdx>,
    pub bench: Vec<PlayerIdx>,
    pub players: &'a [Player],
    pub coach_quality: u8,
    pub home: bool,
    /// Poste occupé par chaque titulaire (même ordre que `lineup`) ; vide = poste naturel.
    pub slots: Vec<Pos>,
    pub captain: Option<PlayerIdx>,
    pub penalty_taker: Option<PlayerIdx>,
    pub fk_taker: Option<PlayerIdx>,
    pub corner_taker: Option<PlayerIdx>,
    /// Influence du dispositif : attaque, milieu, défense.
    pub mods: (f64, f64, f64),
}

impl Side<'_> {
    fn slot(&self, i: usize) -> Pos {
        self.slots.get(i).copied().unwrap_or(self.players[self.lineup[i]].pos)
    }
}

fn eff(p: &Player, a: usize) -> f64 {
    // Le GEN fourni fait foi : son écart avec les attributs compte aussi sur le terrain (V0.12).
    let base = (p.attrs[a] as f64 + p.gen_adj as f64).max(5.0);
    let mood = 1.0 + (p.form as f64 + p.morale as f64) / 400.0;
    let tired = 1.0 - p.fatigue as f64 / 250.0;
    base * mood * tired
}

struct Strength {
    attack: f64,
    mid: f64,
    defense: f64,
    keeper: f64,
}

fn strength(side: &Side) -> Strength {
    // (joueur, poste occupé, coefficient d'adaptation au poste)
    let ps: Vec<(&Player, Pos, f64)> = side
        .lineup
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            let pl = &side.players[p];
            let slot = side.slot(i);
            (pl, slot, pl.fit(slot))
        })
        .collect();
    let avg = |f: &dyn Fn(&Player) -> f64, filter: &dyn Fn(Pos) -> bool| {
        let v: Vec<f64> = ps.iter().filter(|(_, s, _)| filter(*s)).map(|(p, _, k)| f(p) * k).collect();
        if v.is_empty() {
            40.0
        } else {
            v.iter().sum::<f64>() / v.len() as f64
        }
    };
    let coach = 1.0 + (side.coach_quality as f64 - 50.0) / 500.0;
    let home = if side.home { 1.04 } else { 1.0 };
    let lead = if side.captain.is_some_and(|c| side.lineup.contains(&c)) { 1.005 } else { 1.0 };
    let m = coach * home * lead;
    Strength {
        attack: m * side.mods.0 * avg(
            &|p| 0.35 * eff(p, 1) + 0.25 * eff(p, 3) + 0.2 * eff(p, 0) + 0.2 * eff(p, 2),
            &|s| s.line() >= 2,
        ),
        mid: m * side.mods.1 * avg(
            &|p| 0.5 * eff(p, 2) + 0.25 * eff(p, 3) + 0.25 * eff(p, 5),
            &|s| s.line() == 2 || s.line() == 1,
        ),
        defense: m * side.mods.2 * avg(
            &|p| 0.6 * eff(p, 4) + 0.25 * eff(p, 5) + 0.15 * eff(p, 0),
            &|s| s.line() <= 2 && s != Pos::G,
        ),
        keeper: m * avg(&|p| 0.6 * eff(p, 4) + 0.4 * eff(p, 5), &|s| s == Pos::G),
    }
}

fn home_side_fk(home: &Side, away: &Side, h: bool) -> Option<PlayerIdx> {
    if h { home.fk_taker } else { away.fk_taker }
}
fn home_side_corner(home: &Side, away: &Side, h: bool) -> Option<PlayerIdx> {
    if h { home.corner_taker } else { away.corner_taker }
}

fn weighted(s: &mut Stream, items: &[(PlayerIdx, f64)]) -> Option<PlayerIdx> {
    let total: f64 = items.iter().map(|x| x.1.max(0.01)).sum();
    if items.is_empty() {
        return None;
    }
    let mut r = s.next_unit() * total;
    for (i, w) in items {
        r -= w.max(0.01);
        if r <= 0.0 {
            return Some(*i);
        }
    }
    items.last().map(|x| x.0)
}

pub struct Outcome {
    pub result: MatchResult,
    /// Minutes jouées par joueur (pour la fatigue et les statistiques).
    pub minutes: Vec<(PlayerIdx, u8)>,
    pub ratings: Vec<(PlayerIdx, u8)>,
}

/// Simule une rencontre. `knockout` : prolongation et tirs au but en cas d'égalité ;
/// `aggregate` : buts du match aller (domicile actuel, extérieur actuel) pour un match retour.
pub fn play(
    home: &Side,
    away: &Side,
    rng: &mut Stream,
    knockout: bool,
    aggregate: Option<(u8, u8)>,
) -> Outcome {
    let weather =
        ["ensoleillé", "nuageux", "pluie", "vent", "froid"][rng.below(5) as usize].to_string();
    let wf = if weather == "pluie" || weather == "vent" {
        0.93
    } else {
        1.0
    };
    let (sh, sa) = (strength(home), strength(away));
    // Déroute : quand l'écart est très grand, l'équipe dominée s'effondre parfois (scores fleuves, V0.12).
    let rout = |a: &Strength, b: &Strength, rng: &mut Stream| -> f64 {
        let gap = (a.attack + a.mid + a.defense) / (b.attack + b.mid + b.defense).max(1.0);
        if gap > 1.18 && rng.next_unit() < ((gap - 1.18) * 1.6).min(0.35) { 1.3 + rng.next_unit() * (gap - 1.0).min(0.8) * 1.6 } else { 1.0 }
    };
    let rout = (rout(&sh, &sa, rng), rout(&sa, &sh, rng));
    // Poste réellement occupé : un ailier aligné en pointe tire davantage qu'un arrière.
    let mut line_of: std::collections::BTreeMap<PlayerIdx, u8> = Default::default();
    for s in [home, away] {
        for (i, &p) in s.lineup.iter().enumerate() {
            line_of.insert(p, s.slot(i).line());
        }
    }
    let line = |p: PlayerIdx| line_of.get(&p).copied().unwrap_or(home.players[p].pos.line());
    let play_of = |p: PlayerIdx| crate::tactics::profile(&home.players[p].profile).map(|x| x.play).unwrap_or((1.0, 1.0, 1.0));
    let mut on_h: Vec<PlayerIdx> = home.lineup.clone();
    let mut on_a: Vec<PlayerIdx> = away.lineup.clone();
    let mut bench_h = home.bench.clone();
    let mut bench_a = away.bench.clone();
    let mut subs = (0u8, 0u8);
    let mut minutes_in: std::collections::BTreeMap<PlayerIdx, (u8, u8)> = on_h
        .iter()
        .chain(&on_a)
        .map(|&p| (p, (0u8, 90u8)))
        .collect();
    let mut res = MatchResult {
        lineups: vec![],
        hg: 0,
        ag: 0,
        pens: None,
        extra_time: false,
        stats: MatchStats::default(),
        events: vec![],
        attendance: 0,
        weather,
    };
    let mut poss = (0u32, 0u32);
    let mut perf: std::collections::BTreeMap<PlayerIdx, f64> =
        minutes_in.keys().map(|&p| (p, 6.0)).collect();
    let mut sent_off: Vec<PlayerIdx> = vec![];

    let mut minute_loop = |res: &mut MatchResult,
                           from: u8,
                           to: u8,
                           on_h: &mut Vec<PlayerIdx>,
                           on_a: &mut Vec<PlayerIdx>,
                           rng: &mut Stream| {
        for minute in from..=to {
            let ph = sh.mid / (sh.mid + sa.mid)
                * (on_h.len() as f64 / (on_h.len() + on_a.len()) as f64 * 2.0);
            let ph = ph.clamp(0.02, 0.98);
            let ph = ph.powf(params::POSSESSION_GAP) / (ph.powf(params::POSSESSION_GAP) + (1.0 - ph).powf(params::POSSESSION_GAP));
            let home_ball = rng.next_unit() < ph.clamp(0.18, 0.82);
            if home_ball {
                poss.0 += 1
            } else {
                poss.1 += 1
            }
            let (att, def, att_on, def_on, h) = if home_ball {
                (&sh, &sa, &*on_h, &*on_a, true)
            } else {
                (&sa, &sh, &*on_a, &*on_h, false)
            };
            // Écart de niveau amplifié (V0.12) : une nette supériorité se traduit par bien plus d'occasions.
            let (aa, dd) = (att.attack.powf(params::LEVEL_GAP), def.defense.max(1.0).powf(params::LEVEL_GAP));
            let ratio = aa / (aa + dd);
            // Un score déjà fleuve se calme ; aucune équipe ne dépasse 12 buts.
            let (us, them) = if h { (res.hg, res.ag) } else { (res.ag, res.hg) };
            let calm = if us >= params::MAX_MATCH_GOALS { 0.0 } else if us >= them + 5 { 0.55 } else { 1.0 };
            let rout = calm * if h { rout.0 } else { rout.1 };
            let _x = (50.0 + ratio * 40.0) as u8;
            let y = rng.below(100) as u8;
            if rng.next_unit() < (params::SHOT_RATE * ratio * 2.0 * wf * rout).min(0.6) {
                let shooters: Vec<(PlayerIdx, f64)> = att_on
                    .iter()
                    .filter(|&&p| {
                        // Plafond de la saison : personne ne dépasse 60 buts en club.
                        let here = res.events.iter().filter(|e| e.kind == "goal" && e.player == Some(p)).count() as u16;
                        home.players[p].stats.goals + here < params::MAX_SEASON_GOALS
                    })
                    .map(|&p| {
                        let pl = &home.players[p];
                        let w = play_of(p).0 * match line(p) {
                            3 => 4.0,
                            2 => 1.6,
                            1 => 0.35,
                            _ => 0.0,
                        };
                        let fk = if Some(p) == home_side_fk(home, away, h) { 1.3 } else { 1.0 };
                        // Les grands finisseurs sont davantage servis (V0.12).
                        let star = (pl.attrs[1].max(55) as f64 / 75.0).powi(2) * (1.0 + (pl.gen() as f64 - 82.0).max(0.0) * 0.07) * (1.0 + (pl.attrs[1] as f64 - 82.0).max(0.0) * 0.05);
                        (p, w * 75.0 * star * fk)
                    })
                    .collect();
                let Some(shooter) = weighted(rng, &shooters) else {
                    continue;
                };
                let side = if h { 0 } else { 1 };
                if side == 0 {
                    res.stats.shots.0 += 1
                } else {
                    res.stats.shots.1 += 1
                }
                let sp = &home.players[shooter];
                let target = 0.3 + 0.35 * (eff(sp, 1) / 100.0);
                if rng.next_unit() < target {
                    if side == 0 {
                        res.stats.on_target.0 += 1
                    } else {
                        res.stats.on_target.1 += 1
                    }
                    let keeper = def_on
                        .iter()
                        .copied()
                        .find(|&p| home.players[p].pos == Pos::G);
                    let goal_p = 0.30 * (eff(sp, 1) / def.keeper.max(20.0)).powf(1.3) * rout.sqrt();
                    if rng.next_unit() < goal_p.clamp(0.08, 0.75) {
                        if h {
                            res.hg += 1
                        } else {
                            res.ag += 1
                        }
                        let assisters: Vec<(PlayerIdx, f64)> = att_on
                            .iter()
                            .filter(|&&p| p != shooter)
                            .map(|&p| {
                                (
                                    p,
                                    play_of(p).1 * home.players[p].attrs[2] as f64
                                        * if Some(p) == home_side_corner(home, away, h) { 1.4 } else { 1.0 }
                                        * if line(p) >= 2 {
                                            2.0
                                        } else {
                                            0.5
                                        },
                                )
                            })
                            .collect();
                        let assist = if rng.next_unit() < 0.75 {
                            weighted(rng, &assisters)
                        } else {
                            None
                        };
                        *perf.entry(shooter).or_default() += 1.2;
                        if let Some(a) = assist {
                            *perf.entry(a).or_default() += 0.6;
                        }
                        for &d in def_on {
                            *perf.entry(d).or_default() -= 0.15;
                        }
                        res.events.push(MatchEvent {
                            minute,
                            kind: "goal".into(),
                            home_side: h,
                            player: Some(shooter),
                            other: assist,
                            x: 94,
                            y,
                        });
                    } else {
                        if side == 0 {
                            res.stats.saves.1 += 1
                        } else {
                            res.stats.saves.0 += 1
                        }
                        if let Some(k) = keeper {
                            *perf.entry(k).or_default() += 0.25;
                        }
                        res.events.push(MatchEvent {
                            minute,
                            kind: "save".into(),
                            home_side: h,
                            player: Some(shooter),
                            other: keeper,
                            x: 90,
                            y,
                        });
                        if rng.next_unit() < 0.3 {
                            if side == 0 {
                                res.stats.corners.0 += 1
                            } else {
                                res.stats.corners.1 += 1
                            }
                        }
                    }
                } else {
                    res.events.push(MatchEvent {
                        minute,
                        kind: "miss".into(),
                        home_side: h,
                        player: Some(shooter),
                        other: None,
                        x: 85,
                        y,
                    });
                }
            } else if rng.next_unit() < 0.012 {
                if h {
                    res.stats.offsides.0 += 1
                } else {
                    res.stats.offsides.1 += 1
                }
                let fw: Vec<(PlayerIdx, f64)> = att_on
                    .iter()
                    .filter(|&&p| home.players[p].pos.line() == 3)
                    .map(|&p| (p, 1.0))
                    .collect();
                res.events.push(MatchEvent {
                    minute,
                    kind: "offside".into(),
                    home_side: h,
                    player: weighted(rng, &fw),
                    other: None,
                    x: 80,
                    y,
                });
            }
            // Fautes, cartons, blessures.
            if rng.next_unit() < 0.11 {
                let fouler_side_home = !home_ball;
                if fouler_side_home {
                    res.stats.fouls.0 += 1
                } else {
                    res.stats.fouls.1 += 1
                }
                let pool: Vec<(PlayerIdx, f64)> = (if fouler_side_home { &*on_h } else { &*on_a })
                    .iter()
                    .map(|&p| (p, play_of(p).2 * (1.0 + home.players[p].attrs[4] as f64 / 50.0)))
                    .collect();
                if rng.next_unit() < 0.17 {
                    if let Some(p) = weighted(rng, &pool) {
                        let already = res
                            .events
                            .iter()
                            .any(|e| e.kind == "yellow" && e.player == Some(p));
                        let red = already || rng.next_unit() < 0.03;
                        res.events.push(MatchEvent {
                            minute,
                            kind: if red { "red".into() } else { "yellow".into() },
                            home_side: fouler_side_home,
                            player: Some(p),
                            other: None,
                            x: 50,
                            y,
                        });
                        *perf.entry(p).or_default() -= if red { 1.5 } else { 0.3 };
                        if red {
                            sent_off.push(p);
                            if fouler_side_home {
                                on_h.retain(|&q| q != p)
                            } else {
                                on_a.retain(|&q| q != p)
                            }
                            if let Some(m) = minutes_in.get_mut(&p) {
                                m.1 = minute;
                            }
                        }
                    }
                }
            }
            if rng.next_unit() < params::INJURY_RATE {
                let hs = rng.below(2) == 0;
                let pool: Vec<(PlayerIdx, f64)> = (if hs { &*on_h } else { &*on_a })
                    .iter()
                    .map(|&p| (p, 1.0))
                    .collect();
                if let Some(p) = weighted(rng, &pool) {
                    res.events.push(MatchEvent {
                        minute,
                        kind: "injury".into(),
                        home_side: hs,
                        player: Some(p),
                        other: None,
                        x: 50,
                        y,
                    });
                    let (on, bench, n) = if hs {
                        (&mut *on_h, &mut bench_h, &mut subs.0)
                    } else {
                        (&mut *on_a, &mut bench_a, &mut subs.1)
                    };
                    if *n < 5 {
                        let pos = home.players[p].pos;
                        if let Some(bi) = bench
                            .iter()
                            .position(|&b| home.players[b].pos.line() == pos.line())
                            .or(if bench.is_empty() { None } else { Some(0) })
                        {
                            let b = bench.remove(bi);
                            on.retain(|&q| q != p);
                            on.push(b);
                            *n += 1;
                            minutes_in.insert(b, (minute, 90));
                            if let Some(m) = minutes_in.get_mut(&p) {
                                m.1 = minute;
                            }
                            res.events.push(MatchEvent {
                                minute,
                                kind: "sub".into(),
                                home_side: hs,
                                player: Some(b),
                                other: Some(p),
                                x: 50,
                                y: 0,
                            });
                        }
                    }
                }
            }
            // Remplacements tactiques : les cinq changements sont toujours utilisés (V0.12), en trois fenêtres.
            if let Some(goal) = match minute { 60 => Some(2u8), 70 => Some(4), 80 => Some(5), _ => None } {
                for hs in [true, false, true, false, true, false, true, false, true, false] {
                    let (on, bench, n) = if hs {
                        (&mut *on_h, &mut bench_h, &mut subs.0)
                    } else {
                        (&mut *on_a, &mut bench_a, &mut subs.1)
                    };
                    if *n >= goal || bench.is_empty() {
                        continue;
                    }
                    let out = on
                        .iter()
                        .copied()
                        .filter(|&p| home.players[p].pos != Pos::G && minutes_in.get(&p).is_some_and(|m| m.0 == 0))
                        // Les moins bons et les plus fatigués sortent d'abord.
                        .min_by_key(|&p| (perf.get(&p).copied().unwrap_or(6.0) * 100.0) as i64 - home.players[p].fatigue as i64 * 2);
                    if let Some(out) = out {
                        let line = home.players[out].pos.line();
                        if let Some(bi) = bench
                            .iter()
                            .position(|&b| home.players[b].pos.line() == line)
                            .or_else(|| bench.iter().position(|&b| home.players[b].pos != Pos::G))
                        {
                            let b = bench.remove(bi);
                            on.retain(|&q| q != out);
                            on.push(b);
                            *n += 1;
                            minutes_in.insert(b, (minute, 90));
                            if let Some(m) = minutes_in.get_mut(&out) {
                                m.1 = minute;
                            }
                            res.events.push(MatchEvent {
                                minute,
                                kind: "sub".into(),
                                home_side: hs,
                                player: Some(b),
                                other: Some(out),
                                x: 50,
                                y: 0,
                            });
                        }
                    }
                }
            }
        }
    };
    minute_loop(&mut res, 1, 90, &mut on_h, &mut on_a, rng);
    if knockout {
        let (th, ta) = match aggregate {
            Some((ah, aa)) => (res.hg + ah, res.ag + aa),
            None => (res.hg, res.ag),
        };
        if th == ta {
            res.extra_time = true;
            minute_loop(&mut res, 91, 120, &mut on_h, &mut on_a, rng);
            let (th, ta) = match aggregate {
                Some((ah, aa)) => (res.hg + ah, res.ag + aa),
                None => (res.hg, res.ag),
            };
            if th == ta {
                let (mut ph, mut pa) = (0u8, 0u8);
                let mut taker_h: Vec<PlayerIdx> = on_h.clone();
                let mut taker_a: Vec<PlayerIdx> = on_a.clone();
                for (t, side) in [(&mut taker_h, home), (&mut taker_a, away)] {
                    if let Some(pt) = side.penalty_taker {
                        if let Some(i) = t.iter().position(|&x| x == pt) {
                            t.swap(0, i);
                        }
                    }
                }
                let mut k = 0usize;
                loop {
                    for (h, takers) in [(true, &taker_h), (false, &taker_a)] {
                        if takers.is_empty() {
                            continue;
                        }
                        let t = takers[k % takers.len()];
                        let p = 0.72 + home.players[t].attrs[1] as f64 / 1000.0;
                        let scored = rng.next_unit() < p;
                        if scored {
                            if h {
                                ph += 1
                            } else {
                                pa += 1
                            }
                        }
                        res.events.push(MatchEvent {
                            minute: 121,
                            kind: if scored {
                                "pen_scored".into()
                            } else {
                                "pen_missed".into()
                            },
                            home_side: h,
                            player: Some(t),
                            other: None,
                            x: 90,
                            y: 50,
                        });
                    }
                    k += 1;
                    if (k >= 5 && ph != pa) || k > 30 {
                        break;
                    }
                    if k < 5 {
                        let left = (5 - k) as u8;
                        if ph > pa + left || pa > ph + left {
                            break;
                        }
                    }
                }
                if ph == pa {
                    ph += 1;
                }
                res.pens = Some((ph, pa));
            }
        }
    }
    let total = (poss.0 + poss.1).max(1);
    res.stats.possession_home = (poss.0 * 100 / total) as u8;
    let end = if res.extra_time { 120 } else { 90 };
    let minutes = minutes_in
        .into_iter()
        .map(|(p, (a, b))| (p, b.min(end).saturating_sub(a)))
        .collect();
    let ratings = perf
        .into_iter()
        .map(|(p, r)| (p, (r * 10.0).clamp(30.0, 100.0) as u8))
        .collect();
    Outcome {
        result: res,
        minutes,
        ratings,
    }
}

/// Choisit 11 titulaires selon le dispositif du club et 9 remplaçants parmi les joueurs disponibles.
pub fn pick_lineup(
    squad: &[PlayerIdx],
    players: &[Player],
    day: i64,
    formation: &str,
) -> (Vec<PlayerIdx>, Vec<PlayerIdx>) {
    let (xi, _, bench) = crate::tactics::best_xi(squad, players, day, formation);
    (xi, bench)
}
