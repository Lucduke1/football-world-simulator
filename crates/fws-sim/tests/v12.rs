//! Règles de la V0.12 : base King's League, écarts de niveau, buteurs, changements, prêts, entraîneurs, dettes, Europe, Ballon d'Or.
use fws_sim::*;
use std::sync::atomic::AtomicBool;

fn world() -> World {
    World::new_with(2027, fws_rules::official_pyramid(), &[], &[], true)
}
fn idx(w: &World, n: &str) -> usize {
    w.clubs.iter().position(|c| c.name == n).unwrap()
}

#[test]
fn the_supplied_database_is_used_exactly() {
    let w = world();
    let f = kings::file();
    assert_eq!((f.clubs.len(), f.players.len()), (20, 439));
    for k in &f.players {
        let p = w.players.iter().find(|p| p.name == k.name && p.club.is_some_and(|c| w.clubs[c].name == k.club)).unwrap_or_else(|| panic!("{} absent", k.name));
        assert_eq!((p.gen(), p.potential, p.attrs, p.pos.label()), (k.gen, k.pot, k.attrs, k.pos.as_str()), "{}", k.name);
    }
    for (n, budget, debt) in [("Impérial", 200, 1300), ("Immortal", 200, 866), ("Origin", 80, 462), ("Paradise", 140, 933), ("Valiant", 200, 1264)] {
        let c = &w.clubs[idx(&w, n)];
        assert!(c.controlled);
        assert_eq!(c.debts.iter().map(|d| d.initial).sum::<i64>(), debt * 100_000_000, "{n}");
        // Budget fourni, plus les éventuelles primes européennes versées au tirage.
        assert!(c.balance >= budget * 100_000_000, "{n} {}", c.balance);
    }
    // L'option désactivée redonne une King's League générée.
    assert!(!World::new(2027, fws_rules::official_pyramid(), &[], &[]).clubs.iter().any(|c| c.name == "Impérial"));
}

#[test]
fn an_imported_gen_is_kept() {
    let c = [InitClubT { uid: "C1".into(), name: Some("Essai".into()), division: "kings-league".into(), group: "A".into(), ..Default::default() }];
    let p = [InitPlayerT { uid: "P1".into(), name: "Milieu".into(), pos: Some("MC".into()), club_uid: Some("C1".into()), gen: Some(92), potential: Some(94), attrs: Some([74, 83, 89, 93, 77, 72]), ..Default::default() }];
    let w = World::new(1, fws_rules::official_pyramid(), &c, &p);
    let x = w.players.iter().find(|p| p.uid == "P1").unwrap();
    assert_eq!((x.gen(), x.attrs), (92, [74, 83, 89, 93, 77, 72]));
}
use fws_sim::generate::{InitClub as InitClubT, InitPlayer as InitPlayerT};

#[test]
fn three_seasons_follow_the_new_rules() {
    let mut w = world();
    let stop = AtomicBool::new(false);
    let names = |w: &World, cup: u8| { let mut v: Vec<String> = w.euro.iter().find(|e| e.cup == cup).unwrap().clubs.iter().filter(|&&c| w.clubs[c].country == "MIR").map(|&c| w.clubs[c].name.clone()).collect(); v.sort(); v };
    assert_eq!(names(&w, 0), ["Immortal", "Impérial", "Valiant"]);
    assert_eq!(names(&w, 1), ["Origin", "Paradise"]);
    assert_eq!(names(&w, 2), ["Excelsior"]);
    let sc = w.fixtures.iter().find(|f| matches!(f.comp, Competition::UefaSuperCup)).unwrap();
    assert_eq!((w.clubs[sc.home].name.as_str(), w.clubs[sc.away].name.as_str()), ("Valiant", "Bayern Munich"));
    let (mut best, mut widest, mut rotated) = (0u16, 0u8, 0);
    for season in 2027..2030 {
        let r = w.advance_to(w.day + 400, &stop);
        assert!(r.stopped.starts_with("Décision obligatoire"), "{r:?}");
        let res = std::mem::take(&mut w.outbox.results);
        for (f, m) in &res {
            for h in [true, false] {
                let n = m.events.iter().filter(|e| e.kind == "sub" && e.home_side == h).count();
                let club = if h { f.home } else { f.away };
                // Les clubs étrangers n.ont pas de centre de formation : un effectif décimé peut manquer de remplaçants.
                assert!(n == 5 || w.clubs[club].country != "MIR" && n >= 3, "{n} changements : {:?} {}", f.comp, w.clubs[club].name);
            }
            assert!(m.hg <= 12 && m.ag <= 12);
            widest = widest.max(m.hg.max(m.ag));
            rotated += w.minor_match(f.home, f.away, f) as u32;
        }
        assert!(w.players.iter().all(|p| p.team != 0 || p.stats.goals <= 60));
        best = best.max(w.players.iter().filter(|p| p.gen() >= 85 && p.team == 0).map(|p| p.stats.goals).max().unwrap());
        assert_eq!(w.euro_next.iter().map(|v| v.len()).collect::<Vec<_>>(), [3, 2, 1]);
        let b = w.ballon.last().unwrap();
        assert_eq!((b.season, b.top.len()), (season, 10));
        assert!(b.top.iter().any(|n| w.clubs.iter().any(|c| c.uid == n.club_uid && c.country != "MIR")), "classement mondial");
        assert_eq!(w.uefa_supercup.last().unwrap().0, season, "SuperCoupe de l'UEFA chaque saison");
        w.validate_promotions(&[]).unwrap();
        assert!(w.players.iter().filter(|p| p.club.is_none() && !p.retired && p.gen() >= 85).count() <= 1);
    }
    w.upgrade();
    assert_eq!(w.ballon.len(), 3);
    assert!(w.award_history.iter().any(|a| a.award == club_life::BALLON), "le Ballon d'Or mondial survit au chargement");
    assert!(best > 35 && widest >= 10 && rotated > 100, "meilleur buteur {best}, plus large score {widest}, rotations {rotated}");
}

#[test]
fn coaches_loans_and_debt_plans() {
    let mut w = world();
    let stop = AtomicBool::new(false);
    let c = idx(&w, "Impérial");
    let (old, b0, fee) = (w.clubs[c].coach.name.clone(), w.clubs[c].balance, w.coach_severance(c));
    w.fire_coach(c).unwrap();
    assert_eq!(w.clubs[c].balance, b0 - fee);
    assert!(w.fire_coach(c).is_err() && fee > 0);
    let pick = w.coach_market(c)[0].clone();
    w.hire_coach(c, &pick.name).unwrap();
    assert!(w.clubs[c].coach.name == pick.name && w.clubs[c].coach.name != old && w.clubs[c].formation == pick.formation);
    assert_eq!(w.clubs[c].balance, b0 - fee - pick.cost);
    assert!(w.fire_coach(idx(&w, "Guardian")).is_err(), "club non dirigé");
    // Remboursement renforcé cette saison seulement.
    let d = w.clubs[c].debts[0].clone();
    w.set_debt_plan(c, d.id, 2027, 300).unwrap();
    assert!(w.set_debt_plan(c, d.id, 2026, 300).is_err() && w.set_debt_plan(c, d.id, 2028, 50).is_err());
    // Prêt : des clubs se manifestent, l'accord prête le joueur.
    let p = *w.squad(c).iter().min_by_key(|&&p| w.players[p].gen()).unwrap();
    w.list_loan(p, true).unwrap();
    w.advance_to(w.day + 45, &stop);
    assert_eq!(w.clubs[c].debts[0].history.last().unwrap().principal, d.monthly * 3);
    let m = w.mails.iter().find(|m| m.acts.iter().any(|a| a.kind == "loan_accept")).expect("demande de prêt").clone();
    w.mail_action(m.id, "loan_accept", &m.acts[0].arg).unwrap();
    assert!(w.players[p].club != Some(c) && w.loans.iter().any(|l| l.0 == p) && !w.loan_listed.contains(&p));
}
