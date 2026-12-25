//! Mesures : création, saison complète, sauvegarde, chargement ; empreinte de l'état pour comparer deux versions.
//! `cargo run --release -p fws-store --example bench`
use fws_store::{saves::Saves, Store};
use sha2::{Digest, Sha256};
use std::{sync::atomic::AtomicBool, time::Instant};

fn main() {
    let d = std::env::temp_dir().join(format!("fws-bench-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let path = d.join("m.fws");
    let stop = AtomicBool::new(false);
    let mut h = Sha256::new();
    let mut t = Instant::now();
    let mut lap = |n: &str| {
        println!("{n:<28}{:>8} ms", t.elapsed().as_millis());
        t = Instant::now();
    };
    let mut s = Store::open(&path).unwrap();
    s.create_world("w", "Mesure", 11, fws_core::Provenance::Synthetic).unwrap();
    let mut w = s.start_simulation().unwrap();
    lap("création");
    let u = w.clubs[0].uid.clone();
    w.set_mandates(&[("president".into(), u)]).unwrap();
    for season in 1..=2 {
        w.advance_to(w.day + 30, &stop);
        lap("un mois");
        s.save_world(&mut w).unwrap();
        lap("sauvegarde (un mois)");
        Saves::for_world(s.path()).autosave(&s).unwrap();
        lap("point automatique");
        w.advance_to(i64::MAX, &stop);
        lap("reste de la saison");
        h.update(serde_json::to_vec(&w).unwrap());
        lap("empreinte");
        s.save_world(&mut w).unwrap();
        lap(&format!("sauvegarde (saison {season})"));
    }
    let w = s.load_world().unwrap().unwrap();
    lap("chargement");
    println!("joueurs {} · fichier {} Ko · empreinte {:x}", w.players.len(), std::fs::metadata(&path).unwrap().len() / 1024, h.finalize());
    drop(s);
    let _ = std::fs::remove_dir_all(&d);
}
