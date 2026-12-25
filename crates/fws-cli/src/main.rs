//! `fws` — banc d'essai sans interface (§118). Le même code que l'application, sans affichage.

use fws_core::Provenance;
use fws_rng::{fingerprint, WorldSeed, RNG_ALGORITHM};
use fws_store::Store;
use std::process::ExitCode;

const USAGE: &str = "usage :
  fws rng-check [graine]                      tire 1000 nombres sur 3 flux et affiche leurs empreintes
  fws new-world <fichier> <nom> <graine> [official|synthetic|sandbox]
  fws info <fichier>                          affiche le monde et la version du schéma
  fws rename <fichier> <nouveau nom> <rôle>   renomme le monde (journalisé)
  fws log <fichier>                           affiche le journal des actions
  fws migrate <fichier> <version>             migre le fichier (sur copie vérifiée)
  fws check <fichier>                         vérification d'intégrité";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erreur : {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<(), String> {
    let a = |i: usize| {
        args.get(i)
            .map(String::as_str)
            .ok_or_else(|| USAGE.to_string())
    };
    let err = |e: fws_store::StoreError| e.to_string();
    match args.first().map(String::as_str) {
        Some("rng-check") => {
            let seed: u64 = args
                .get(1)
                .map(|s| s.parse().map_err(|_| "graine invalide"))
                .transpose()?
                .unwrap_or(2027);
            println!("algorithme : {RNG_ALGORITHM}");
            for path in ["match/test", "transfer/test", "generation/test"] {
                let mut s = WorldSeed(seed).stream(path);
                let v: Vec<u64> = (0..1000).map(|_| s.next_u64()).collect();
                println!("{path:<18} {:016x}", fingerprint(&v));
            }
            Ok(())
        }
        Some("new-world") => {
            let p = args.get(4).map(String::as_str).unwrap_or("synthetic");
            let prov = Provenance::parse(p).ok_or(format!("provenance inconnue : {p}"))?;
            if prov == Provenance::Official {
                return Err("un monde officiel ne peut pas être créé avant l'import validé des données officielles (§8, §121, V0.3)".into());
            }
            let seed: u64 = a(3)?.parse().map_err(|_| "graine invalide")?;
            let mut s = Store::open(a(1)?).map_err(err)?;
            let uid = format!("world-{seed:016x}");
            let w = s.create_world(&uid, a(2)?, seed, prov).map_err(err)?;
            println!("{}", serde_json::to_string_pretty(&w).unwrap());
            Ok(())
        }
        Some("info") => {
            let s = Store::open(a(1)?).map_err(err)?;
            println!(
                "{}",
                serde_json::to_string_pretty(&s.world().map_err(err)?).unwrap()
            );
            Ok(())
        }
        Some("rename") => {
            let mut s = Store::open(a(1)?).map_err(err)?;
            let w = s.rename_world(a(2)?, a(3)?).map_err(err)?;
            println!("{}", serde_json::to_string_pretty(&w).unwrap());
            Ok(())
        }
        Some("log") => {
            let s = Store::open(a(1)?).map_err(err)?;
            for e in s.edit_log().map_err(err)? {
                println!(
                    "jour {:>5}  {:<6} {:<12} {}.{} : {:?} → {:?}",
                    e.world_day, e.actor, e.role, e.entity, e.field, e.old_value, e.new_value
                );
            }
            Ok(())
        }
        Some("migrate") => {
            let v: u32 = a(2)?.parse().map_err(|_| "version invalide")?;
            fws_store::migrate_file(std::path::Path::new(a(1)?), v).map_err(err)?;
            println!("schéma porté en version {v}");
            Ok(())
        }
        Some("check") => {
            let s = Store::open_raw(a(1)?).map_err(err)?;
            s.check_integrity().map_err(err)?;
            println!(
                "intégrité : ok (schéma v{})",
                s.schema_version().map_err(err)?
            );
            Ok(())
        }
        // Commande de test (non documentée dans l'aide) : écrit des lots de 1000 événements,
        // un lot par transaction, sans fin. Sert au test de coupure réelle (processus tué).
        Some("stress-write") => {
            let s = Store::open(a(1)?).map_err(err)?;
            let mut batch = 0u64;
            loop {
                s.conn()
                    .execute_batch("BEGIN IMMEDIATE")
                    .map_err(|e| e.to_string())?;
                for i in 0..1000u64 {
                    s.conn()
                        .execute(
                            "INSERT INTO world_event (idempotency_key, world_day, kind, payload_json, engine_version) VALUES (?1, 0, 'stress', '{}', 'test')",
                            [format!("stress/{batch}/{i}")],
                        )
                        .map_err(|e| e.to_string())?;
                }
                s.conn()
                    .execute_batch("COMMIT")
                    .map_err(|e| e.to_string())?;
                batch += 1;
                if batch == 1 {
                    println!("premier lot écrit");
                }
            }
        }
        _ => Err(USAGE.into()),
    }
}
