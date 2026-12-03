#![allow(unused_imports)] // the unix-only test leaves the imports unused on Windows
//! `gatetrain record` and the advice built from recorded builds: builds that run outside a chain (a worker's `cargo test` with its own
//! target folder) leave wall time, peak memory and target-folder growth in the ledger, and `advise` names the costly ones.
use gatetrain_core::builds::{advise_builds, advise_flaky, advise_targets, all, ensure_table, insert, largest_targets, run_and_measure, BuildRec, TargetInfo};
use gatetrain_core::ledger::Ledger;

fn rec(cmd: &str, wall: f64, grow_mb: f64) -> BuildRec {
    BuildRec {
        id: format!("b-{cmd}-{wall}"),
        started_at: "2026-12-04T10:00:00Z".into(),
        host: "h1".into(),
        command: cmd.into(),
        cwd: "/w".into(),
        wall_s: wall,
        exit: 0,
        peak_rss_mb: Some(900.0),
        target_dir: Some("/t/a".into()),
        target_before_mb: Some(100.0),
        target_after_mb: Some(100.0 + grow_mb),
    }
}

#[cfg(unix)]
#[test]
fn a_recorded_command_stores_wall_time_exit_and_target_growth() {
    let t = tempfile::tempdir().unwrap();
    let script = format!("head -c 3000000 /dev/zero > {}/x; exit 3", t.path().display());
    let r = run_and_measure(&["sh".into(), "-c".into(), script], Some(t.path()), "h1").unwrap();
    assert_eq!(r.exit, 3, "the command's own exit code is kept");
    assert!(r.wall_s >= 0.0);
    let grew = r.target_after_mb.unwrap() - r.target_before_mb.unwrap();
    assert!(grew > 2.5 && grew < 3.5, "target grew by {grew} MB, expected about 2.9");
    assert!(r.peak_rss_mb.is_some_and(|m| m > 0.0), "peak memory is read on unix");
    let l = Ledger::open_in_memory().unwrap();
    ensure_table(&l).unwrap();
    insert(&l, &r).unwrap();
    let back = all(&l).unwrap();
    assert_eq!(back.len(), 1);
    assert_eq!(back[0].exit, 3);
}

#[test]
fn the_slowest_command_is_named_with_its_evidence() {
    let recs = vec![rec("cargo test -p mr-server", 300.0, 500.0), rec("cargo test -p mr-server", 340.0, 100.0), rec("cargo test -p mr-server", 320.0, 0.0), rec("cargo build -p mr-kernel", 20.0, 5.0)];
    let a = advise_builds(&recs);
    let slow = a.iter().find(|x| x.rule == "advise.build-slow").expect("a slow-build advice");
    assert!(slow.subject.contains("cargo test -p mr-server"), "{}", slow.subject);
    assert!(slow.evidence.iter().any(|e| e.contains("3 recorded") && e.contains("median 320")), "{:?}", slow.evidence);
    assert!(slow.evidence.iter().any(|e| e.contains("peak memory")), "{:?}", slow.evidence);
}

#[test]
fn nothing_recorded_gives_no_build_advice() {
    assert!(advise_builds(&[]).is_empty());
}

#[test]
fn target_folders_are_listed_largest_first_with_their_last_use() {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir(root.path().join("small")).unwrap();
    std::fs::create_dir(root.path().join("big")).unwrap();
    std::fs::write(root.path().join("small/f"), vec![0u8; 1_000]).unwrap();
    std::fs::write(root.path().join("big/f"), vec![0u8; 2_000_000]).unwrap();
    let t = largest_targets(&[root.path().to_string_lossy().into()], 5);
    assert_eq!(t.len(), 2);
    assert!(t[0].path.ends_with("big"), "{:?}", t);
    assert!(t[0].mb > 1.5);
    assert!(t[0].idle_days < 1.0, "just written, idle {}", t[0].idle_days);
}

#[test]
fn a_large_idle_target_is_advised_with_size_and_idle_days_and_nothing_is_applied() {
    let t = vec![TargetInfo { path: "/b/target-x".into(), mb: 40_000.0, idle_days: 9.0 }, TargetInfo { path: "/b/target-y".into(), mb: 100.0, idle_days: 0.1 }];
    let a = advise_targets(&t);
    let x = a.iter().find(|x| x.rule == "advise.target-size").expect("target advice");
    assert!(x.subject.contains("/b/target-x"));
    assert!(x.evidence.iter().any(|e| e.contains("39.1 GB") && e.contains("idle 9.0 days")), "{:?}", x.evidence);
    assert!(x.move_line.contains("gatetrain tidy"), "it names the command, it does not run it: {}", x.move_line);
}

#[test]
fn flaky_steps_are_advised_with_their_counts() {
    let a = advise_flaky(&[("web-tests".into(), Some("abc".into()), 2, 1)]);
    assert_eq!(a.len(), 1);
    assert_eq!(a[0].rule, "advise.flaky");
    assert!(a[0].evidence.iter().any(|e| e.contains("2 green") && e.contains("1 red")), "{:?}", a[0].evidence);
    assert!(advise_flaky(&[]).is_empty());
}

#[cfg(unix)]
#[test]
fn a_link_to_a_target_folder_is_not_counted_twice() {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir(root.path().join("real")).unwrap();
    std::fs::write(root.path().join("real/f"), vec![0u8; 2_000_000]).unwrap();
    std::os::unix::fs::symlink(root.path().join("real"), root.path().join("alias")).unwrap();
    let t = largest_targets(&[root.path().to_string_lossy().into()], 5);
    assert_eq!(t.len(), 1, "the link is the same bytes as its target: {t:?}");
    assert!(t[0].path.ends_with("real"));
}
