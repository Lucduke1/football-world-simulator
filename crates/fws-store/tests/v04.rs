//! Monde officiel à partir du fichier de l'utilisateur, simulation, sauvegarde et réouverture.

use fws_import::{analyse, propose, read_file};
use fws_rules::official_pyramid;
use fws_store::Store;
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::AtomicBool;

const USER_FILE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../data/official/Mireva_128_clubs.xlsx"
);

#[test]
fn official_world_from_the_users_file_simulates_saves_and_reopens() {
    if !Path::new(USER_FILE).exists() {
        eprintln!("fichier de l'utilisateur absent : test ignoré");
        return;
    }
    let src = read_file(Path::new(USER_FILE)).unwrap();
    let maps: Vec<_> = src.sheets.iter().map(propose).collect();
    let a = analyse(&src, &maps, &official_pyramid(), &BTreeSet::new());
    assert_eq!(a.report.errors(), 0);
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("mireva.fws");
    let mut s = Store::create_official_world(
        &path,
        "Miréva",
        2027,
        &a,
        Path::new(USER_FILE),
        &official_pyramid(),
    )
    .unwrap();
    let mut w = s.start_simulation().unwrap();
    assert_eq!(w.clubs.iter().filter(|c| c.kind == 0).count(), 512 + 59 + 52);
    let official_clubs = w
        .clubs
        .iter()
        .filter(|c| c.provenance == fws_sim::Provenance::Official && c.country == "MIR")
        .count();
    assert_eq!(official_clubs, 128);
    let controlled: Vec<_> = w
        .clubs
        .iter()
        .filter(|c| c.controlled)
        .map(|c| c.name.clone())
        .collect();
    assert_eq!(controlled.len(), 5, "{controlled:?} / {:?}", w.notes);
    let official_players = w
        .players
        .iter()
        .filter(|p| p.provenance == fws_sim::Provenance::Official)
    // 504 joueurs de Miréva fournis + 2 joueurs fournis de la base mondiale.
        .count();
    assert_eq!(
        official_players, 506,
        "seuls les joueurs rattachés à un club de Miréva sont placés : {:?}",
        w.notes
    );
    let imperial = w.clubs.iter().position(|c| c.name == "Impérial").unwrap();
    assert_eq!(w.clubs[imperial].capacity, 75_000);
    // Dette fournie par le classeur Osiris, reprise telle quelle.
    assert_eq!(w.clubs[imperial].debts.iter().map(|d| d.initial).sum::<i64>(), 1_300_000_000_00);
    assert!(w.clubs[imperial].debts.iter().all(|d| d.from_file));

    let stop = AtomicBool::new(false);
    let r = w.advance_to(w.day + 45, &stop);
    assert!(r.matches > 0, "{r:?}");
    s.save_world(&mut w).unwrap();
    drop(s);

    let s = Store::open(&path).unwrap();
    let mut w2 = s.load_world().unwrap().unwrap();
    assert_eq!((w2.day, w2.season), (w.day, w.season));
    assert_eq!(
        w2.standings("kings-league", "A")
            .iter()
            .map(|r| r.points)
            .collect::<Vec<_>>(),
        w.standings("kings-league", "A")
            .iter()
            .map(|r| r.points)
            .collect::<Vec<_>>()
    );
    for c in [0usize, imperial, 300] {
        assert_eq!(
            s.ledger_sum(&w2.clubs[c].uid).unwrap(),
            w2.clubs[c].balance,
            "journal = solde pour {}",
            w2.clubs[c].name
        );
    }
    assert!(!s.news_page(0, 10, None).unwrap().is_empty());
    // Même suite après réouverture qu'en continu.
    let r1 = w.advance_to(w.day + 10, &stop);
    let r2 = w2.advance_to(w2.day + 10, &stop);
    assert_eq!(r1.matches, r2.matches);
    assert_eq!(
        w.standings("national", "A")
            .iter()
            .map(|r| (r.club, r.points))
            .collect::<Vec<_>>(),
        w2.standings("national", "A")
            .iter()
            .map(|r| (r.club, r.points))
            .collect::<Vec<_>>()
    );
}
