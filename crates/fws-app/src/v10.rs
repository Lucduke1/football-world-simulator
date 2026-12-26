//! Commandes de la V0.10 : mandats, dossiers d'enquête, dettes, Coupe de Miréva, sélections, fiche joueur.
//! Les droits sont vérifiés dans le moteur (mandats), jamais d'après ce que déclare l'interface.

use super::*;
use fws_sim::model::{Competition, Fixture, KIND_NATION};
use fws_sim::World;
use serde_json::{json, Value};

fn d(day: i64) -> String {
    fws_core::WorldDay(day).to_civil().to_string()
}

fn mandates_json(w: &World) -> Vec<Value> {
    w.mandates.iter().map(|m| {
        let c = w.clubs.iter().position(|c| c.uid == m.entity);
        let kind = match c { Some(c) if w.clubs[c].kind == KIND_NATION => "nation", Some(_) => "club", None => "org" };
        json!({ "id": m.id, "role": m.role, "role_name": fws_sim::mandates::role_name(&m.role), "entity": m.entity, "kind": kind, "since": d(m.since),
            "name": c.map(|c| w.clubs[c].name.clone()).unwrap_or_else(|| "MFA".into()),
            "detail": c.map(|c| if kind == "club" { format!("{} {}", w.division_name(&w.clubs[c].division), w.clubs[c].group) } else { "Sélection nationale".into() }).unwrap_or_else(|| "Organisation".into()),
            "balance": c.filter(|_| kind == "club").map(|c| w.clubs[c].balance),
            "next": c.and_then(|c| w.next_match_day(c)).map(d),
            "unread": w.mails.iter().filter(|x| !x.read && x.roles.contains(&m.role) && (x.club.is_none() || x.club == c)).count() })
    }).collect()
}

#[tauri::command]
pub fn mandates_state(state: State<AppState>) -> CmdResult<Value> {
    with_sim(&state, |w| json!({ "mandates": mandates_json(w),
        "nations": w.ranked(None).into_iter().map(|n| json!([w.clubs[w.nations[n].club].uid, w.nations[n].name])).collect::<Vec<_>>() }))
}
#[tauri::command]
pub fn mandate_add(state: State<AppState>, role: String, entity: String) -> CmdResult<String> {
    mutate(&state, |w| w.add_mandate(&role, &entity))
}
#[tauri::command]
pub fn mandate_remove(state: State<AppState>, id: u32) -> CmdResult<String> {
    mutate(&state, |w| w.remove_mandate(id))
}
/// Choix des responsabilités à la création de la partie (avant le premier jour joué).
#[tauri::command]
pub fn mandates_set(state: State<AppState>, list: Vec<(String, String)>) -> CmdResult<()> {
    mutate(&state, |w| {
        if w.fixtures.iter().any(|f| f.result.is_some()) {
            return Err("la partie a commencé : ajoutez ou quittez les fonctions une par une".into());
        }
        w.set_mandates(&list)
    })
}

// ---------- Dossiers d'enquête ----------
fn case_json(w: &World, c: &fws_sim::cases::Case, full: bool) -> Value {
    let a = w.case_analysis(c.id);
    let read = c.pieces.iter().filter(|p| p.read).count();
    let status = match (&c.decision, &c.outcome) { (None, _) => "à décider", (_, None) => "décision rendue, suites en attente", _ => "clos" };
    let mut v = json!({ "id": c.id, "club": c.club, "club_uid": c.club_uid, "kind": c.kind, "subject": c.subject, "opened": d(c.opened_day), "status": status,
        "risk": a.as_ref().map(|a| a.risk), "risk_label": a.as_ref().map(|a| a.risk_label), "read": read, "pieces_count": c.pieces.len(),
        "waiting": c.waiting.as_ref().map(|x| json!({ "action": fws_sim::cases::ACTIONS.iter().find(|a| a.0 == x.0).map(|a| a.1), "until": d(x.1) })) });
    if full {
        let o = v.as_object_mut().unwrap();
        o.insert("question".into(), json!(c.question));
        o.insert("amount".into(), json!(c.amount));
        o.insert("severity".into(), json!(c.severity));
        // Le contenu d'une pièce n'est transmis qu'une fois consultée ; la vérité du dossier n'est jamais transmise.
        o.insert("pieces".into(), json!(c.pieces.iter().map(|p| json!({ "id": p.id, "kind": p.kind, "title": p.title, "source": p.source, "date": d(p.day), "read": p.read,
            "text": if p.read { json!(p.text) } else { Value::Null }, "reliability": if p.read { json!(p.reliability) } else { Value::Null } })).collect::<Vec<_>>()));
        o.insert("log".into(), json!(c.log.iter().map(|l| json!([d(l.0), l.1])).collect::<Vec<_>>()));
        o.insert("decision".into(), json!(c.decision));
        o.insert("outcome".into(), json!(c.outcome));
        o.insert("analysis".into(), json!(a));
        o.insert("actions".into(), json!(fws_sim::cases::ACTIONS.iter().map(|a| json!({ "key": a.0, "label": a.1, "days": a.2, "done": c.done.iter().any(|x| x == a.0) })).collect::<Vec<_>>()));
    }
    v
}
#[tauri::command]
pub fn cases_state(state: State<AppState>, id: Option<u32>) -> CmdResult<Value> {
    with_sim(&state, |w| json!({ "can": w.holds("mfa"), "trust": w.mfa_trust,
        "cases": w.cases.iter().rev().map(|c| case_json(w, c, false)).collect::<Vec<_>>(),
        "old": w.investigations,
        "current": id.and_then(|i| w.cases.iter().find(|c| c.id == i)).map(|c| case_json(w, c, true)) }))
}
#[tauri::command]
pub fn case_open(state: State<AppState>, club_uid: String, subject: String) -> CmdResult<u32> {
    mutate(&state, |w| { w.need_role("mfa")?; let c = club_idx(w, &club_uid)?; if w.clubs[c].country != "MIR" { return Err("la MFA n'enquête que sur les clubs de Miréva".into()); } w.open_case(c, &subject, true) })
}
#[tauri::command]
pub fn case_read(state: State<AppState>, id: u32, piece: u32) -> CmdResult<()> {
    mutate(&state, |w| { w.need_role("mfa")?; w.case_read(id, piece) })
}
#[tauri::command]
pub fn case_action(state: State<AppState>, id: u32, action: String) -> CmdResult<String> {
    mutate(&state, |w| { w.need_role("mfa")?; w.case_action(id, &action) })
}
#[allow(clippy::too_many_arguments)]
#[tauri::command]
pub fn case_decide(state: State<AppState>, id: u32, decision: String, motive: String, points: i32, fine_eur: i64, ban_days: i64, licence: bool) -> CmdResult<String> {
    mutate(&state, |w| { w.need_role("mfa")?; w.case_decide(id, &decision, &motive, points, fine_eur, ban_days, licence) })
}

// ---------- Dettes ----------
#[tauri::command]
pub fn debts_state(state: State<AppState>, club_uid: String) -> CmdResult<Value> {
    with_sim(&state, |w| {
        let c = club_idx(w, &club_uid)?;
        let v = &w.clubs[c].debts;
        let sum = |f: &dyn Fn(&fws_sim::debts::Debt) -> i64| v.iter().map(f).sum::<i64>();
        Ok(json!({ "club": w.clubs[c].name, "season": w.season, "can": w.can(c, &["president"]), "balance": w.clubs[c].balance, "next_due": w.next_due(),
            "initial": sum(&|d| d.initial), "remaining": sum(&|d| d.remaining), "paid": sum(&|d| d.paid_principal), "interest": sum(&|d| d.paid_interest),
            "monthly": v.iter().filter(|d| d.remaining > 0).map(|d| d.monthly.min(d.remaining) + d.next_interest()).sum::<i64>(),
            "monthly_revenue": fws_sim::debts::monthly_revenue(w, c),
            "debts": v.iter().map(|x| json!({ "id": x.id, "creditor": x.creditor, "purpose": x.purpose, "initial": x.initial, "remaining": x.remaining, "rate": x.rate_bp as f64 / 100.0,
                "monthly": if x.remaining > 0 { x.monthly.min(x.remaining) } else { 0 }, "next_interest": x.next_interest(), "months_left": x.months_left(), "start": d(x.start),
                "paid": x.paid_principal, "interest": x.paid_interest, "missed": x.missed, "plans": w.debt_plans.iter().filter(|p| p.club == c && p.debt == x.id && p.season >= w.season).map(|p| json!([p.season, p.percent])).collect::<Vec<_>>(), "from_file": x.from_file,
                "history": x.history.iter().rev().map(|h| json!({ "date": d(h.day), "principal": h.principal, "interest": h.interest, "kind": h.kind })).collect::<Vec<_>>() })).collect::<Vec<_>>() }))
    })?
}
#[tauri::command]
pub fn debt_repay(state: State<AppState>, club_uid: String, id: u32, euros: i64) -> CmdResult<String> {
    mutate(&state, |w| { let c = club_idx(w, &club_uid)?; w.need(c, &["president"])?; w.repay_debt(c, id, euros) })
}

// ---------- Confrontations à élimination directe ----------
fn score(f: &Fixture) -> Option<String> {
    f.result.as_ref().map(|r| format!("{}-{}{}{}", r.hg, r.ag, if r.extra_time { " ap" } else { "" }, r.pens.map(|(a, b)| format!(" ({a}-{b} tab)")).unwrap_or_default()))
}
/// Regroupe les matchs aller et retour d'un tour ; `a` est le club qui reçoit à l'aller.
fn ties(w: &World, legs: Vec<&Fixture>) -> Vec<Value> {
    let mut out: Vec<Value> = vec![];
    let mut seen: std::collections::BTreeSet<(usize, usize)> = Default::default();
    for f in &legs {
        let k = (f.home.min(f.away), f.home.max(f.away));
        if !seen.insert(k) { continue; }
        let (a, b) = (f.home, f.away);
        let ms: Vec<&&Fixture> = legs.iter().filter(|g| (g.home.min(g.away), g.home.max(g.away)) == k).collect();
        let (mut ga, mut gb, mut pens) = (0i32, 0i32, None);
        for m in &ms {
            if let Some(r) = &m.result {
                let (h, x) = (r.hg as i32, r.ag as i32);
                if m.home == a { ga += h; gb += x; } else { ga += x; gb += h; }
                if let Some((p, q)) = r.pens { pens = Some(if m.home == a { (p, q) } else { (q, p) }); }
            }
        }
        let done = ms.iter().all(|m| m.result.is_some());
        let first = ga > gb || (ga == gb && pens.is_some_and(|(p, q)| p > q));
        out.push(json!({ "a": w.clubs[a].name, "a_uid": w.clubs[a].uid, "b": w.clubs[b].name, "b_uid": w.clubs[b].uid, "mine": w.clubs[a].controlled || w.clubs[b].controlled,
            "legs": ms.iter().map(|m| json!({ "id": m.id, "season": w.season, "date": d(m.day), "home": w.clubs[m.home].name, "away": w.clubs[m.away].name, "score": score(m) })).collect::<Vec<_>>(),
            "agg": if ms.iter().any(|m| m.result.is_some()) { json!([ga, gb]) } else { Value::Null }, "pens": pens,
            "winner": if done { json!(w.clubs[if first { a } else { b }].uid) } else { Value::Null } }));
    }
    out
}
fn goals(w: &World, key: &str) -> Vec<Value> {
    let mut v: Vec<_> = w.comp_goals.iter().filter(|g| g.0 == key).collect();
    v.sort_by_key(|g| (std::cmp::Reverse(g.2), g.1));
    v.into_iter().take(20).map(|g| json!({ "uid": w.players[g.1].uid, "name": w.players[g.1].name, "club": w.players[g.1].club.map(|c| w.clubs[c].name.clone()), "goals": g.2 })).collect()
}

#[tauri::command]
pub fn cup_state(state: State<AppState>) -> CmdResult<Value> {
    with_sim(&state, |w| {
        let dates = fws_sim::schedule::season_dates(w.season);
        let name = |r: u8| match r { 9 => "Finale".to_string(), 8 => "Demi-finales".into(), 7 => "Quarts de finale".into(), 6 => "Huitièmes de finale".into(), 5 => "Seizièmes de finale".into(), r => format!("Tour {r}") };
        let rounds: Vec<Value> = (1u8..=9).map(|r| {
            let legs: Vec<&Fixture> = w.fixtures.iter().filter(|f| matches!(f.comp, Competition::Cup { round, .. } if round == r)).collect();
            let done = !legs.is_empty() && legs.iter().all(|f| f.result.is_some());
            let draw = if r == 9 { dates.cup_final - 14 } else { dates.cup_legs[2 * (r as usize - 1)] - 7 };
            let days = if r == 9 { vec![d(dates.cup_final)] } else { vec![d(dates.cup_legs[2 * (r as usize - 1)]), d(dates.cup_legs[2 * (r as usize - 1) + 1])] };
            json!({ "n": r, "name": name(r), "clubs": 512 >> (r - 1), "status": if legs.is_empty() { "à venir" } else if done { "terminé" } else { "en cours" }, "draw": if r == 1 { Value::Null } else { json!(d(draw)) }, "days": days, "ties": ties(w, legs) })
        }).collect();
        let sc = w.fixtures.iter().find(|f| matches!(f.comp, Competition::SuperCup));
        json!({ "season": w.season, "round": w.cup_round, "alive": w.cup_alive.len(), "rounds": rounds, "scorers": goals(w, "cup"),
            "alive_list": if w.cup_alive.len() <= 64 { json!(w.cup_alive.iter().map(|&c| json!([w.clubs[c].uid, w.clubs[c].name])).collect::<Vec<_>>()) } else { Value::Null },
            "mine": w.clubs.iter().enumerate().filter(|(_, c)| c.controlled && c.kind == 0).map(|(i, c)| json!([c.uid, c.name, w.cup_alive.contains(&i)])).collect::<Vec<_>>(),
            "winner": w.cup_finalists().map(|x| w.clubs[x.0].name.clone()),
            "supercup": { "date": d(dates.super_cup), "tie": sc.map(|f| ties(w, vec![f])), "result": w.supercup.as_ref().map(|s| json!([w.clubs[s.0].name, w.clubs[s.1].name, s.2])) } })
    })
}

pub fn euro_extra(w: &World, cup: u8) -> Value {
    const N: [&str; 5] = ["Barrages", "Huitièmes de finale", "Quarts de finale", "Demi-finales", "Finale"];
    let rounds: Vec<Value> = (1u8..=5).filter_map(|s| {
        let legs: Vec<&Fixture> = w.fixtures.iter().filter(|f| matches!(f.comp, Competition::Euro { cup: c, stage, .. } if c == cup && stage == s)).collect();
        (!legs.is_empty()).then(|| json!({ "name": N[s as usize - 1], "ties": ties(w, legs) }))
    }).collect();
    let mut m: Vec<&Fixture> = w.fixtures.iter().filter(|f| matches!(f.comp, Competition::Euro { cup: c, stage: 0, .. } if c == cup)).collect();
    m.sort_by_key(|f| (f.day, f.id));
    let days: Vec<Value> = m.iter().map(|f| json!({ "md": if let Competition::Euro { md, .. } = f.comp { md } else { 0 }, "id": f.id, "season": w.season, "date": d(f.day), "home": w.clubs[f.home].name, "home_uid": w.clubs[f.home].uid, "away": w.clubs[f.away].name, "away_uid": w.clubs[f.away].uid, "score": score(f) })).collect();
    json!({ "rounds": rounds, "matches": days, "scorers": goals(w, &format!("euro{cup}")) })
}

// ---------- Sélections ----------
fn match_json(w: &World, f: &Fixture) -> Value {
    json!({ "id": f.id, "season": w.season, "date": d(f.day), "competition": f.comp.label(&|x| w.division_name(x)), "home": w.clubs[f.home].name, "home_uid": w.clubs[f.home].uid, "away": w.clubs[f.away].name, "away_uid": w.clubs[f.away].uid, "score": score(f) })
}
#[tauri::command]
pub fn intl_state(state: State<AppState>) -> CmdResult<Value> {
    with_sim(&state, |w| {
        let comps: Vec<Value> = w.intl.iter().map(|c| {
            let groups: Vec<Value> = (0..c.groups.len()).map(|g| json!({ "letter": group_letter(g), "league": if c.key == "ldn" { json!(["A", "B", "C"][if g < 4 { 0 } else if g < 8 { 1 } else { 2 }]) } else { Value::Null },
                "rows": w.intl_table(&c.key, g as u8).into_iter().map(|r| json!({ "uid": w.clubs[r.club].uid, "name": w.clubs[r.club].name, "p": r.played, "w": r.won, "d": r.drawn, "l": r.lost, "gf": r.gf, "ga": r.ga, "pts": r.points, "mine": w.clubs[r.club].controlled, "qualified": c.qualified.contains(&r.club) })).collect::<Vec<_>>() })).collect();
            let mut ko: std::collections::BTreeMap<std::cmp::Reverse<u8>, Vec<&Fixture>> = Default::default();
            for f in &w.fixtures {
                if let Competition::Intl { key, ko: true, round, .. } = &f.comp { if *key == c.key { ko.entry(std::cmp::Reverse(*round)).or_default().push(f); } }
            }
            let rounds: Vec<Value> = ko.into_values().map(|v| json!({ "name": if let Competition::Intl { label, .. } = &v[0].comp { label.clone() } else { String::new() }, "ties": ties(w, v) })).collect();
            let mut ms: Vec<&Fixture> = w.fixtures.iter().filter(|f| matches!(&f.comp, Competition::Intl { key, .. } if *key == c.key)).collect();
            ms.sort_by_key(|f| (f.day, f.id));
            json!({ "key": c.key, "name": c.name, "done": c.stage == 99, "groups": groups, "rounds": rounds, "winner": c.winner.map(|x| w.clubs[x].name.clone()), "runner_up": c.runner_up.map(|x| w.clubs[x].name.clone()),
                "qualified": c.qualified.iter().map(|&x| w.clubs[x].name.clone()).collect::<Vec<_>>(), "scorers": goals(w, &format!("intl-{}", c.key)), "matches": ms.into_iter().map(|f| match_json(w, f)).collect::<Vec<_>>() })
        }).collect();
        json!({ "season": w.season, "comps": comps,
            "ranking": w.ranked(None).into_iter().map(|n| { let x = &w.nations[n]; json!({ "uid": w.clubs[x.club].uid, "name": x.name, "conf": fws_sim::intl::CONFS[x.conf as usize], "points": x.points, "mine": w.clubs[x.club].controlled }) }).collect::<Vec<_>>(),
            "history": w.intl_history.iter().rev().map(|h| json!({ "season": h.season, "comp": h.comp, "winner": h.winner, "runner_up": h.runner_up, "score": h.score, "scorer": h.scorer })).collect::<Vec<_>>() })
    })
}
fn group_letter(g: usize) -> String {
    ((b'A' + (g % 26) as u8) as char).to_string()
}

#[tauri::command]
pub fn selection_state(state: State<AppState>, uid: String) -> CmdResult<Value> {
    with_sim(&state, |w| {
        let c = club_idx(w, &uid)?;
        let n = w.nation_of(c).ok_or("ce n'est pas une sélection")?;
        let called = &w.nations[n].callups;
        let row = |p: usize| { let x = &w.players[p]; json!({ "uid": x.uid, "name": x.name, "pos": x.pos.label(), "age": x.age(fws_core::WorldDay(w.day)), "gen": x.gen(), "potential": x.potential, "form": x.form, "fatigue": x.fatigue,
            "club": x.club.map(|c| w.clubs[c].name.clone()), "caps": x.caps.0, "goals": x.caps.1, "injured": x.injured_until > w.day, "called": called.contains(&p) }) };
        let mut e = w.eligible(n);
        e.sort_by_key(|&p| (std::cmp::Reverse(w.players[p].gen()), p));
        let mut ms: Vec<&Fixture> = w.fixtures.iter().filter(|f| f.home == c || f.away == c).collect();
        ms.sort_by_key(|f| (f.day, f.id));
        Ok(json!({ "uid": uid, "name": w.nations[n].name, "conf": fws_sim::intl::CONFS[w.nations[n].conf as usize], "points": w.nations[n].points,
            "rank": w.ranked(None).iter().position(|&x| x == n).map(|i| i + 1), "coach": w.clubs[c].coach.name, "can": w.can(c, &["national_coach"]), "locked": w.list_locked(c),
            "callups": called.iter().map(|&p| row(p)).collect::<Vec<_>>(), "eligible": e.into_iter().take(150).map(row).collect::<Vec<_>>(), "matches": ms.into_iter().map(|f| match_json(w, f)).collect::<Vec<_>>() }))
    })?
}
#[tauri::command]
pub fn selection_call(state: State<AppState>, uid: String, player_uid: String, on: bool) -> CmdResult<String> {
    mutate(&state, |w| { let c = club_idx(w, &uid)?; w.need(c, &["national_coach"])?; let p = player_idx(w, &player_uid)?; if on { w.call_up(c, p) } else { w.drop_callup(c, p) } })
}
#[tauri::command]
pub fn selection_auto(state: State<AppState>, uid: String) -> CmdResult<String> {
    mutate(&state, |w| { let c = club_idx(w, &uid)?; w.need(c, &["national_coach"])?; w.auto_callups(c) })
}

// ---------- Fiche joueur ----------
#[tauri::command]
pub fn player_profile(state: State<AppState>, uid: String) -> CmdResult<Value> {
    let (seasons, transfers) = {
        let g = state.world.lock().unwrap();
        let s = g.as_ref().ok_or("aucun monde ouvert")?;
        (s.player_seasons(&uid).map_err(|e| fail(&state, e))?, s.transfers_of(&uid).map_err(|e| fail(&state, e))?)
    };
    with_sim(&state, |w| {
        let p = player_idx(w, &uid)?;
        let x = &w.players[p];
        let club = |u: &Option<String>| u.as_ref().and_then(|u| w.clubs.iter().find(|c| &c.uid == u)).map(|c| c.name.clone()).unwrap_or_else(|| "Libre".into());
        let mut lines: Vec<Value> = seasons.iter().filter_map(|j| serde_json::from_str(j).ok()).collect();
        if !x.retired && !lines.iter().any(|l| l["season"] == json!(w.season)) {
            let mut cur = json!(w.season_line(p));
            cur["current"] = json!(true);
            lines.insert(0, cur);
        }
        let honours = |season: i64, l: &mut Value| {
            // Récompenses individuelles remises après la clôture de la saison.
            let aw: Vec<&str> = w.award_history.iter().filter(|a| a.season as i64 == season && a.player_uid.as_deref() == Some(&uid)).map(|a| a.award.as_str()).collect();
            l["awards"] = json!(aw);
        };
        for l in lines.iter_mut() { let s = l["season"].as_i64().unwrap_or(0); honours(s, l); }
        let owner = x.club;
        Ok(json!({ "player": player_out(w, p), "profile": x.profile, "alt": x.alt.iter().map(|q| q.label()).collect::<Vec<_>>(), "birth": format!("{:04}-{:02}-{:02}", x.birth.0, x.birth.1, x.birth.2),
            "team": x.team, "value_cents": w.market_value(p), "wage_cents": x.wage, "season": w.season, "ban": x.suspended, "injured_until": if x.injured_until > w.day { json!(d(x.injured_until)) } else { Value::Null },
            "stats": { "clean": x.stats.clean_sheets, "yellows": x.stats.yellows, "reds": x.stats.reds }, "caps": x.caps, "caps_season": x.caps_season,
            "nation": w.nations.iter().find(|n| n.callups.contains(&p)).map(|n| n.name.clone()),
            "status": w.market_status(p), "interest": w.interested_clubs(p).into_iter().map(|c| w.clubs[c].name.clone()).collect::<Vec<_>>(),
            "manage": owner.is_some_and(|c| w.can(c, &["president", "sporting_director"])), "academy": owner.is_some_and(|c| x.team != 0 && w.can(c, &["president", "sporting_director", "coach"])),
            "buyers": w.mandates.iter().filter(|m| m.role == "president" || m.role == "sporting_director").filter_map(|m| w.clubs.iter().position(|c| c.uid == m.entity)).filter(|&c| Some(c) != owner).collect::<std::collections::BTreeSet<_>>().into_iter().map(|c| json!([w.clubs[c].uid, w.clubs[c].name])).collect::<Vec<_>>(),
            "seasons": lines, "titles": x.titles, "pos_changes": x.pos_changes.iter().map(|c| json!([c.0, c.1.label(), c.2.label()])).collect::<Vec<_>>(),
            "awards": w.award_history.iter().filter(|a| a.player_uid.as_deref() == Some(&uid)).map(|a| json!([a.season, a.award, a.club])).collect::<Vec<_>>(),
            "transfers": transfers.iter().map(|t| json!({ "date": t.date, "from": club(&t.from_uid), "to": club(&Some(t.to_uid.clone())), "fee": t.fee, "kind": t.kind })).collect::<Vec<_>>() }))
    })?
}

/// Page précise pour les supporters de l'historique : palmarès d'un club.
#[tauri::command]
pub fn club_honours(state: State<AppState>, uid: String) -> CmdResult<Value> {
    with_sim(&state, |w| { let c = club_idx(w, &uid)?; Ok(json!({ "honours": w.clubs[c].honours, "philosophy": w.clubs[c].philosophy, "style": fws_sim::tactics::get(&w.clubs[c].formation).style, "tactics": w.clubs[c].tactics })) })?
}

pub fn status_mandates(w: &World) -> Vec<Value> {
    mandates_json(w)
}

// ---------- V0.12 : entraîneur, liste des prêts, années de remboursement renforcé ----------
const CLUB_BOSS: [&str; 2] = ["president", "sporting_director"];

#[tauri::command]
pub fn coach_state(state: State<AppState>, club_uid: String) -> CmdResult<Value> {
    with_sim(&state, |w| {
        let c = club_idx(w, &club_uid)?;
        Ok(json!({ "name": w.clubs[c].coach.name, "quality": w.clubs[c].coach.quality, "formation": w.clubs[c].formation, "interim": w.interim.contains(&c), "can": w.can(c, &CLUB_BOSS),
            "severance": w.coach_severance(c), "market": w.coach_market(c) }))
    })?
}
#[tauri::command]
pub fn coach_fire(state: State<AppState>, club_uid: String) -> CmdResult<String> {
    mutate(&state, |w| { let c = club_idx(w, &club_uid)?; w.need(c, &CLUB_BOSS)?; w.fire_coach(c) })
}
#[tauri::command]
pub fn coach_hire(state: State<AppState>, club_uid: String, name: String) -> CmdResult<String> {
    mutate(&state, |w| { let c = club_idx(w, &club_uid)?; w.need(c, &CLUB_BOSS)?; w.hire_coach(c, &name) })
}
#[tauri::command]
pub fn list_loan(state: State<AppState>, player_uid: String, on: bool) -> CmdResult<String> {
    mutate(&state, |w| { let p = player_idx(w, &player_uid)?; w.need(w.players[p].club.ok_or("joueur sans club")?, &CLUB_BOSS)?; w.list_loan(p, on) })
}
#[tauri::command]
pub fn debt_plan(state: State<AppState>, club_uid: String, id: u32, season: i32, percent: i64) -> CmdResult<String> {
    mutate(&state, |w| { let c = club_idx(w, &club_uid)?; w.need(c, &["president"])?; w.set_debt_plan(c, id, season, percent) })
}
