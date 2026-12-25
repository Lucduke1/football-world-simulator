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
  fws check <fichier>                         vérification d'intégrité
  fws import-preview <données> [monde]        analyse un fichier de données sans rien écrire
  fws import <monde> <données> [--overwrite]  importe (point de restauration et copie du source avant)
  fws create-official <monde> <nom> <graine> <données>
                                              crée le monde officiel si les divisions 1 à 4 sont complètes
  fws pyramid                                 affiche la pyramide officielle";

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
        Some("pyramid") => {
            let p = fws_rules::official_pyramid();
            p.validate().map_err(|e| e.to_string())?;
            for d in &p.divisions {
                let groups: Vec<String> = d
                    .groups
                    .iter()
                    .map(|g| format!("{}:{}", g.letter, g.size))
                    .collect();
                println!(
                    "niveau {} {:<16} {:>3} clubs  groupes {}",
                    d.level,
                    d.name,
                    d.club_count(),
                    groups.join(" ")
                );
            }
            println!(
                "total : {} clubs, {} groupes",
                p.total_clubs(),
                p.total_groups()
            );
            Ok(())
        }
        Some("import-preview") => {
            let known = match args.get(2) {
                Some(w) => Store::open(w).map_err(err)?.club_ids().map_err(err)?,
                None => Default::default(),
            };
            let a = analyse_path(a(1)?, &known)?;
            print_report(&a);
            Ok(())
        }
        Some("import") => {
            let mut s = Store::open(a(1)?).map_err(err)?;
            let a_ = analyse_path(a(2)?, &s.club_ids().map_err(err)?)?;
            print_report(&a_);
            let overwrite = args.iter().any(|x| x == "--overwrite");
            let out = s
                .import_with_safety(
                    &a_,
                    std::path::Path::new(a(2)?),
                    &fws_store::ImportOptions {
                        role: "efl_manager".into(),
                        overwrite,
                    },
                )
                .map_err(err)?;
            println!("{}", serde_json::to_string_pretty(&out).unwrap());
            Ok(())
        }
        Some("create-official") => {
            let seed: u64 = a(3)?.parse().map_err(|_| "graine invalide")?;
            let analysis = analyse_path(a(4)?, &Default::default())?;
            print_report(&analysis);
            let s = Store::create_official_world(
                std::path::Path::new(a(1)?),
                a(2)?,
                seed,
                &analysis,
                std::path::Path::new(a(4)?),
                &fws_rules::official_pyramid(),
            )
            .map_err(err)?;
            println!(
                "{}",
                serde_json::to_string_pretty(&s.world().map_err(err)?).unwrap()
            );
            Ok(())
        }
        _ => Err(USAGE.into()),
    }
}

fn analyse_path(
    path: &str,
    known: &std::collections::BTreeSet<String>,
) -> Result<fws_import::Analysis, String> {
    let src = fws_import::read_file(std::path::Path::new(path))?;
    let maps: Vec<_> = src.sheets.iter().map(fws_import::propose).collect();
    Ok(fws_import::analyse(
        &src,
        &maps,
        &fws_rules::official_pyramid(),
        known,
    ))
}

fn print_report(a: &fws_import::Analysis) {
    let r = &a.report;
    println!("fichier : {} (sha256 {})", r.file_name, &r.sha256[..12]);
    for s in &r.sheets {
        match s.entity {
            Some(e) => println!(
                "  feuille « {} » → {} : {} ligne(s)",
                s.sheet,
                e.label(),
                s.rows
            ),
            None => println!("  feuille « {} » : ignorée", s.sheet),
        }
        if !s.ignored_columns.is_empty() {
            println!("    colonnes ignorées : {}", s.ignored_columns.join(", "));
        }
    }
    println!(
        "{} erreur(s), {} avertissement(s)",
        r.errors(),
        r.warnings()
    );
    for i in r.issues.iter().take(40) {
        let row = i
            .row
            .map(|r| format!("ligne {r}"))
            .unwrap_or_else(|| "feuille".into());
        println!("  [{:?}] {} {} : {}", i.severity, i.sheet, row, i.message);
    }
    if r.issues.len() > 40 {
        println!("  … et {} autre(s)", r.issues.len() - 40);
    }
    let problems = fws_store::official_readiness_from(&a.clubs, &fws_rules::official_pyramid());
    if problems.is_empty() {
        println!("monde officiel : prêt");
    } else {
        println!("monde officiel : pas encore possible");
        for p in problems {
            println!("  - {p}");
        }
    }
}
