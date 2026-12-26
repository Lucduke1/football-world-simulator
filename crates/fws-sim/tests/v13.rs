//! Règles de la V0.13 : suspensions purgées et plafonnées, blessures plus courtes, contrats hors Miréva, recrutement européen.
use fws_sim::*;
use std::sync::atomic::AtomicBool;

fn world() -> World {
    World::new_with(2027, fws_rules::official_pyramid(), &[], &[], true)
}
fn abroad(w: &World, p: &Player) -> bool {
    p.club.is_some_and(|c| w.clubs[c].kind == 0 && w.clubs[c].country != "MIR")
}

#[test]
fn a_suspension_is_served_even_off_the_pitch() {
    let mut w = world();
    let c = w.clubs.iter().position(|c| c.name == "Immortal").unwrap();
    for n in ["Axel Sombret", "Assan Ouédraogo"] {
        assert!(w.players.iter().any(|p| p.name == n && p.club == Some(c)), "{n}");
    }
    let p = w.squad(c)[3];
    w.players[p].suspended = 3;
    let stop = AtomicBool::new(false);
    w.advance_to(w.day + 90, &stop);
    assert_eq!(w.players[p].suspended.min(1), w.players[p].suspended, "suspension jamais purgée");
    assert!(w.players.iter().all(|p| p.suspended <= 3));
}

#[test]
fn contracts_abroad_last_two_years_and_europe_recruits_in_mireva() {
    let mut w = world();
    let stop = AtomicBool::new(false);
    let check = |w: &World| {
        for p in w.players.iter().filter(|p| !p.retired && abroad(w, p)) {
            assert!(p.contract_end_year >= w.season + 1, "{} {}", p.name, p.contract_end_year);
        }
    };
    assert!(w.players.iter().filter(|p| abroad(&w, p)).all(|p| p.contract_end_year >= 2029));
    let mut bought = 0;
    for _ in 0..2 {
        let r = w.advance_to(w.day + 400, &stop);
        assert!(r.stopped.starts_with("Décision obligatoire"), "{r:?}");
        let t = std::mem::take(&mut w.outbox.transfers);
        bought += t.iter().filter(|t| t.from.is_some_and(|c| w.clubs[c].country == "MIR") && w.clubs[t.to].country != "MIR").count();
        w.validate_promotions(&[]).unwrap();
        check(&w);
    }
    assert!(bought > 0, "aucun départ vers l'Europe");
}
