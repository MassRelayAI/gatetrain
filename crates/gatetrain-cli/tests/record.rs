//! `gatetrain record -- <command>` writes one build row, keeps the command exit code, and `advise` names the build.
#![cfg(unix)]
use std::process::Command;

fn gt() -> Command {
    Command::new(env!("CARGO_BIN_EXE_gatetrain"))
}

#[test]
fn record_stores_a_build_and_advise_prints_it_with_evidence() {
    let d = tempfile::tempdir().unwrap();
    let db = d.path().join("g.db");
    let tgt = d.path().join("target");
    std::fs::create_dir(&tgt).unwrap();
    for _ in 0..3 {
        let o = gt().args(["record", "--db"]).arg(&db).arg("--target").arg(&tgt).args(["--host", "h1", "--", "sh", "-c", "sleep 0.1; exit 2"]).output().unwrap();
        assert_eq!(o.status.code(), Some(2), "record passes the command exit code through: {}", String::from_utf8_lossy(&o.stderr));
    }
    let o = gt().args(["advise", "--host", "h1", "--db"]).arg(&db).output().unwrap();
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(out.contains("[advise.build-slow] sh -c sleep 0.1;"), "{out}");
    assert!(out.contains("3 recorded run(s)") && out.contains("3 of 3 exited non-zero"), "{out}");
}
