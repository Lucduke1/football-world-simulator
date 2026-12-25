//! Règles de la mise à jour V0.10 : mandats, dossiers, dettes, sélections, SuperCoupe, formations, historique.
use fws_sim::*;
use std::collections::BTreeSet;
use std::sync::atomic::AtomicBool;

fn world() -> World {
    World::new(2027, fws_rules::official_pyramid(), &[], &[])
}

#[test]
fn several_mandates_are_independent_and_checked() {
    let mut w = world();
    let (a, b, n) = (w.clubs[0].uid.clone(), w.clubs[1].uid.clone(), w.clubs[w.nations[0].club].uid.clone());
    w.set_mandates(&[("president".into(), a.clone()), ("president".into(), b.clone()), ("sporting_director".into(), w.clubs[2].uid.clone()), ("mfa".into(), String::new()), ("national_coach".into(), n)]).unwrap();
    assert_eq!(w.mandates.len(), 5);
    assert!(w.clubs[0].controlled && w.clubs[1].controlled && w.clubs[2].controlled && !w.clubs[3].controlled);
    assert!(w.add_mandate("president", &a).is_err(), "pas deux fois la même fonction");
    assert!(w.need(2, &["president"]).is_err() && w.need(2, &["sporting_director"]).is_ok());
    assert!(w.need_role("mfa").is_ok() && w.need_role("efl_manager").is_err());
    // Finances indépendantes.
    let (x, y) = (w.clubs[0].balance, w.clubs[1].balance);
    w.inject(0, 1_000_00).unwrap();
    assert_eq!((w.clubs[0].balance, w.clubs[1].balance), (x + 1_000_00, y));
    let id = w.mandates.iter().find(|m| m.entity == b).unwrap().id;
    w.remove_mandate(id).unwrap();
    assert!(!w.clubs[1].controlled && w.clubs[0].controlled);
}

#[test]
fn cases_must_be_studied_and_decisions_have_consequences() {
    let mut w = world();
    let stop = AtomicBool::new(false);
    let mut seen = BTreeSet::new();
    for c in 0..12 {
        let id = w.open_case(c, "", true).unwrap();
        assert!(w.case_decide(id, "disciplinaire", "motif", 3, 1000, 0, false).unwrap_err().contains("étudiez"));
        let a = w.case_analysis(id).unwrap();
        assert!(!a.inconsistencies.is_empty() && !a.gaps.is_empty() && a.risks.len() == 4 && a.consequences.len() == 4);
        w.case_action(id, "approfondir").unwrap();
        assert!(w.case_action(id, "convoquer").is_err(), "un acte à la fois");
    }
    w.advance_to(w.day + 15, &stop);
    let ids: Vec<u32> = w.cases.iter().map(|c| c.id).collect();
    for (k, id) in ids.iter().enumerate() {
        let n = w.cases.iter().find(|c| c.id == *id).unwrap().pieces.len();
        assert_eq!(n, 6, "deux pièces nouvelles");
        for p in 1..=n as u32 { w.case_read(*id, p).unwrap(); }
        w.case_decide(*id, ["classer", "disciplinaire", "transmettre", "administratif"][k % 4], "motif", 3, 1000, 0, k % 8 == 3).unwrap();
    }
    w.advance_to(w.day + 60, &stop);
    for c in w.cases.iter().filter(|c| ids.contains(&c.id)) {
        assert!(c.outcome.is_some() || c.log.iter().any(|l| l.1.contains("rouvert")));
        seen.insert((c.guilty, c.outcome.is_some()));
        if c.sanction.is_some_and(|s| s.1 > 0) {
            let i = w.clubs.iter().position(|x| x.uid == c.club_uid).unwrap();
            assert_eq!(w.clubs[i].points_penalty, if c.guilty { 3 } else { 0 }, "sanction annulée pour un club innocent");
        }
    }
    assert!(seen.len() >= 2 && w.mfa_trust != 70, "{seen:?} confiance {}", w.mfa_trust);
}

#[test]
fn a_full_cycle_with_national_teams_supercup_debts_and_history() {
    let mut w = world();
    let stop = AtomicBool::new(false);
    let nat = w.nations.iter().find(|n| n.name == "France").unwrap().club;
    let nuid = w.clubs[nat].uid.clone();
    w.add_mandate("national_coach", &nuid).unwrap();
    let elig = w.eligible(w.nation_of(nat).unwrap());
    assert!(elig.len() >= 25);
    let p = w.squad(nat)[5];
    w.drop_callup(nat, p).unwrap();
    assert!(!w.squad(nat).contains(&p));
    w.call_up(nat, p).unwrap();
    assert!(w.call_up(nat, w.squad(0)[0]).is_err(), "nationalité vérifiée");
    let l = w.auto_lineup(nat, "3-4-1-2");
    w.save_lineup(nat, l).unwrap();
    let debt0: i64 = w.clubs.iter().flat_map(|c| &c.debts).map(|d| d.remaining).sum();
    assert!(debt0 > 0);
    for (season, comps) in [(2027, vec!["qeuro", "euro", "copa", "can"]), (2028, vec!["ldn"]), (2029, vec!["qcdm-eur", "qcdm-ame", "qcdm-afr", "qcdm-asi", "cdm"])] {
        assert_eq!(w.season, season);
        let r = w.advance_to(w.day + 400, &stop);
        assert!(r.stopped.starts_with("Décision obligatoire"), "{r:?}");
        for k in &comps {
            let c = w.intl.iter().find(|c| c.key == *k).unwrap_or_else(|| panic!("{k} absente en {season}"));
            assert_eq!(c.stage, 99, "{k} terminée");
        }
        let main = w.intl.iter().find(|c| c.finals || c.key == "ldn").unwrap();
        assert!(main.winner.is_some());
        assert_eq!(w.intl.iter().find(|c| c.key == "euro").map(|c| c.qualified.len()).unwrap_or(24), 24);
        assert_eq!(w.intl.iter().find(|c| c.key == "cdm").map(|c| c.qualified.len()).unwrap_or(32), 32);
        // Aucune sélection ni aucun club ne joue deux fois le même jour.
        let mut seen = BTreeSet::new();
        for f in &w.fixtures {
            assert!(seen.insert((f.day, f.home)) && seen.insert((f.day, f.away)), "deux matchs le même jour : {:?}", f.comp);
        }
        // SuperCoupe : après toutes les compétitions de clubs, entre le champion et le vainqueur (ou finaliste) de la Coupe.
        let sc = w.fixtures.iter().find(|f| matches!(f.comp, Competition::SuperCup)).expect("SuperCoupe jouée");
        let last = w.fixtures.iter().filter(|f| matches!(f.comp, Competition::League { .. } | Competition::Cup { .. } | Competition::Euro { .. } | Competition::Playoff { .. })).map(|f| f.day).max().unwrap();
        assert!(sc.day > last);
        let champ = w.standings("kings-league", "A")[0].club;
        let (cup, fin) = w.cup_finalists().unwrap();
        assert_eq!(BTreeSet::from([sc.home, sc.away]), BTreeSet::from([champ, if cup == champ { fin } else { cup }]));
        let (sw, _, _) = w.supercup.clone().unwrap();
        assert!(w.clubs[sw].honours.iter().any(|h| h.0 == season && h.1.contains("SuperCoupe")));
        assert!(w.outbox.ledger.iter().all(|l| l.amount % 100 == 0), "aucun centime");
        w.validate_promotions(&[]).unwrap();
        let lines = std::mem::take(&mut w.outbox.seasons);
        assert!(lines.iter().filter(|l| l.season == season && l.apps > 0).count() > 5000);
        assert!(lines.iter().any(|l| l.caps > 0) && lines.iter().any(|l| !l.titles.is_empty()) && lines.iter().any(|l| l.spells.len() > 1));
        let arch = w.outbox.archives.iter().find(|a| a.season == season).unwrap();
        assert!(arch.supercup.is_some() && arch.others.len() >= 4, "{:?}", arch.others);
    }
    let paid = w.clubs.iter().flat_map(|c| &c.debts).filter(|d| d.paid_principal > 0 && d.paid_interest > 0).count();
    assert!(paid > 200, "{paid} dettes en remboursement");
    let missed = w.clubs.iter().flat_map(|c| &c.debts).filter(|d| d.missed > 0).count();
    eprintln!("dettes : {paid} remboursées en partie, {missed} en retard ; historique international : {:?}", w.intl_history.iter().map(|h| format!("{} {}", h.comp, h.winner)).collect::<Vec<_>>());
    assert!(w.clubs.iter().all(|c| c.balance % 100 == 0));
    // Remboursement anticipé.
    let c = w.clubs.iter().position(|c| c.balance > 100_00 && c.debts.iter().any(|d| d.remaining > 100_00)).unwrap();
    let d = w.clubs[c].debts.iter().find(|d| d.remaining > 100_00).unwrap().clone();
    let b = w.clubs[c].balance;
    w.repay_debt(c, d.id, 100).unwrap();
    assert_eq!(w.clubs[c].balance, b - 100_00);
}

#[test]
fn formations_are_complete_varied_and_used_by_the_ai() {
    let mut used = BTreeSet::new();
    for f in FORMATIONS {
        let t = tactics::get(f);
        assert_eq!(t.slots.len(), 11, "{f}");
        assert_eq!(t.slots.iter().filter(|s| s.pos == Pos::G).count(), 1);
        let at: BTreeSet<_> = t.slots.iter().map(|s| (s.x, s.y)).collect();
        assert_eq!(at.len(), 11, "deux joueurs au même endroit : {f}");
        // Le nom du dispositif correspond aux défenseurs placés.
        let d = t.slots.iter().filter(|s| s.pos != Pos::G && s.y < 35).count();
        assert_eq!(d.to_string(), f[..1], "{f}");
        assert!(used.insert(at), "{f} identique à un autre");
    }
    let w = world();
    let kinds: BTreeSet<&str> = w.clubs.iter().filter(|c| c.country == "MIR").map(|c| c.formation.as_str()).collect();
    assert!(kinds.len() >= 14, "{kinds:?}");
}

#[test]
fn squads_have_wingers_and_distinct_profiles() {
    let w = world();
    let n = |x: Pos| w.players.iter().filter(|p| p.team == 0 && p.pos == x).count();
    assert!(n(Pos::BU) < n(Pos::AG) + n(Pos::AD), "moins d'avants-centres que d'ailiers");
    assert!(n(Pos::MDC) > 0 && n(Pos::MOC) > 0 && n(Pos::DC) > n(Pos::DD));
    let best = w.players.iter().filter(|p| p.uid.starts_with("NATP")).map(|p| p.potential.max(p.gen())).max().unwrap();
    assert!(best <= 88, "joueur de complément trop fort : {best}");
    let prof: BTreeSet<&str> = w.players.iter().map(|p| p.profile.as_str()).collect();
    assert_eq!(prof.len(), tactics::PROFILES.len(), "{prof:?}");
    let avg = |name: &str, a: usize| { let v: Vec<u32> = w.players.iter().filter(|p| p.profile == name && p.uid.starts_with("GENP")).map(|p| p.attrs[a] as u32).collect(); v.iter().sum::<u32>() / v.len() as u32 };
    assert!(avg("Ailier rapide et dribbleur", 0) > avg("Ailier créatif", 0) + 5);
    assert!(avg("Ailier créatif", 2) > avg("Ailier rapide et dribbleur", 2) + 5);
    assert!(avg("Buteur pivot", 5) > avg("Buteur de profondeur", 5) + 8);
    assert!(avg("Latéral défensif", 4) > avg("Latéral offensif", 4) + 5);
    let same: BTreeSet<(Pos2, [u8; 6])> = w.players.iter().map(|p| (p.pos.label(), p.attrs)).collect();
    assert!(same.len() * 100 / w.players.len() >= 97, "joueurs trop semblables : {} sur {}", same.len(), w.players.len());
}
type Pos2 = &'static str;
