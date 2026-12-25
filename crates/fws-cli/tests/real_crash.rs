//! Coupure réelle (§120) : un processus qui écrit dans la base est tué brutalement
//! (SIGKILL sous Linux, TerminateProcess sous Windows), sans aucune chance de se fermer proprement.
//! Après coup, la base doit être intègre et ne contenir que des lots complets.

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::time::Duration;

#[test]
fn killing_the_process_mid_write_never_leaves_a_partial_batch() {
    let bin = env!("CARGO_BIN_EXE_fws");
    for (round, wait_ms) in [5u64, 40, 120, 250, 500].into_iter().enumerate() {
        let d = tempfile::tempdir().unwrap();
        let db = d.path().join("coupure.fws");
        let status = Command::new(bin)
            .args(["new-world", db.to_str().unwrap(), "Coupure", "1"])
            .stdout(Stdio::null())
            .status()
            .unwrap();
        assert!(status.success());

        let mut child = Command::new(bin)
            .args(["stress-write", db.to_str().unwrap()])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        // Attendre que l'écriture ait réellement commencé, puis tuer en plein lot.
        let mut first = String::new();
        BufReader::new(child.stdout.take().unwrap())
            .read_line(&mut first)
            .unwrap();
        std::thread::sleep(Duration::from_millis(wait_ms));
        child.kill().unwrap();
        child.wait().unwrap();

        let out = Command::new(bin)
            .args(["check", db.to_str().unwrap()])
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "tour {round} : intégrité KO : {}",
            String::from_utf8_lossy(&out.stderr)
        );

        let s = fws_store::Store::open(&db).unwrap();
        let n = s.event_count().unwrap();
        assert!(n >= 1000, "tour {round} : le premier lot validé a disparu");
        assert_eq!(
            n % 1000,
            0,
            "tour {round} : lot partiel de {} événements après la coupure",
            n % 1000
        );
        assert_eq!(s.world().unwrap().name, "Coupure");
    }
}
