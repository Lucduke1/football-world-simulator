//! V0.10 : sauvegarde et réouverture avec mandats, dossiers, dettes, sélections ; historique par saison ; parties V0.9.
use fws_store::Store;
use std::sync::atomic::AtomicBool;

#[test]
fn new_features_survive_a_save_and_history_is_recorded() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("m.fws");
    let mut s = Store::open(&path).unwrap();
    s.create_world("w", "M", 11, fws_core::Provenance::Synthetic).unwrap();
    let mut w = s.start_simulation().unwrap();
    let u: Vec<String> = [0, 1, w.nations[3].club].iter().map(|&c| w.clubs[c].uid.clone()).collect();
    w.set_mandates(&[("president".into(), u[0].clone()), ("sporting_director".into(), u[1].clone()), ("national_coach".into(), u[2].clone())]).unwrap();
    w.open_case(5, "", true).unwrap();
    let stop = AtomicBool::new(false);
    w.advance_to(w.day + 400, &stop);
    // Sans mandat à la MFA, la nouvelle saison s'ouvre seule.
    assert_eq!(w.season, 2028);
    s.save_world(&mut w).unwrap();
    drop(s);
    let s = Store::open(&path).unwrap();
    let mut w2 = s.load_world().unwrap().unwrap();
    let (x, y) = (serde_json::to_value(&w).unwrap(), serde_json::to_value(&w2).unwrap());
    for (k, v) in x.as_object().unwrap() {
        // Les notes de la cérémonie sont des nombres à virgule : comparées par la suite de la partie, pas au dernier chiffre.
        if k != "ceremony" {
            assert!(v == &y[k], "champ {k} modifié par la réouverture");
        }
    }
    for c in [0usize, 1, 200, 511] {
        assert_eq!(s.ledger_sum(&w2.clubs[c].uid).unwrap(), w2.clubs[c].balance);
    }
    let p = w2.squad(0).into_iter().find(|&p| w2.players[p].career_apps > 0).unwrap();
    let rows = s.player_seasons(&w2.players[p].uid).unwrap();
    assert_eq!(rows.len(), 1);
    let l: fws_sim::model::SeasonLine = serde_json::from_str(&rows[0]).unwrap();
    assert!(l.season == 2027 && l.apps as u32 == w2.players[p].career_apps && l.value_end > 0);
    let r1 = w.advance_to(w.day + 60, &stop);
    let r2 = w2.advance_to(w2.day + 60, &stop);
    assert_eq!((r1.matches, w.fixtures.len()), (r2.matches, w2.fixtures.len()));
}

/// Vraies parties écrites par la V0.9 (dossier donné par FWS_OLD_SAVES) : ouverture, complément, suite, nouvelle saison.
#[test]
fn saves_from_v09_are_upgraded() {
    let Ok(dir) = std::env::var("FWS_OLD_SAVES") else {
        eprintln!("FWS_OLD_SAVES absent : test ignoré");
        return;
    };
    let d = tempfile::tempdir().unwrap();
    std::thread::scope(|sc| {
        for n in ["a.fws", "b.fws", "c.fws"] {
            let (src, path) = (std::path::Path::new(&dir).join(n), d.path().join(n));
            sc.spawn(move || {
                std::fs::copy(&src, &path).unwrap();
                let mut s = Store::open(&path).unwrap();
                let mut w = s.load_world().unwrap().unwrap();
                assert!(!w.mandates.is_empty() && w.holds("mfa") && !w.nations.is_empty(), "{n}");
                assert!(w.award_history.iter().all(|a| !a.award.contains("Ballon")));
                assert!(w.players.iter().all(|p| !p.profile.is_empty() && p.start.0 > 0));
                assert_eq!(w.clubs.iter().filter(|c| c.kind == 0).count(), 512 + 59 + 52);
                if n == "a.fws" { assert!(w.euro.iter().all(|e| e.clubs.len() == 36)); } else { assert!(w.euro.iter().any(|e| e.clubs.len() < 36)); }
                s.save_world(&mut w).unwrap();
                for c in (0..w.clubs.len()).filter(|&c| w.clubs[c].country == "MIR").step_by(37) {
                    assert_eq!(s.ledger_sum(&w.clubs[c].uid).unwrap(), w.clubs[c].balance, "{n} : journal = solde");
                }
                let stop = AtomicBool::new(false);
                if w.proposed.is_none() { w.advance_to(w.day + 400, &stop); }
                w.validate_promotions(&[]).unwrap();
                assert!(w.euro.iter().all(|e| e.clubs.len() == 36) && !w.intl.is_empty(), "{n} : nouveaux formats la saison suivante");
                w.advance_to(w.day + 100, &stop);
                s.save_world(&mut w).unwrap();
                assert!(!s.player_seasons(&w.players[0].uid).unwrap().is_empty());
            });
        }
    });
}
