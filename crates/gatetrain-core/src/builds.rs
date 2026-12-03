//! Builds outside a chain. `gatetrain record -- <command>` runs a command (a worker's `cargo test`, say) and stores one row: wall time,
//! the exit code, peak memory of the command's process tree where the platform says it, and how much its target folder grew.
//! `advise` then names the costliest commands, the largest target folders and the flaky steps. Everything here only measures and prints;
//! nothing removes a file (that stays `tidy`).
use crate::advise::{Advice, Minutes};
use crate::ledger::Ledger;
use crate::runs::FlakyRow;
use std::path::Path;
use std::time::Instant;

#[derive(Debug, Clone)]
pub struct BuildRec {
    pub id: String,
    pub started_at: String,
    pub host: String,
    pub command: String,
    pub cwd: String,
    pub wall_s: f64,
    pub exit: i64,
    /// the largest resident memory any process of the command reached; None where the platform does not say
    pub peak_rss_mb: Option<f64>,
    pub target_dir: Option<String>,
    pub target_before_mb: Option<f64>,
    pub target_after_mb: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct TargetInfo {
    pub path: String,
    pub mb: f64,
    pub idle_days: f64,
}

pub fn ensure_table(l: &Ledger) -> crate::Result<()> {
    l.conn.execute(
        "CREATE TABLE IF NOT EXISTS builds (id TEXT PRIMARY KEY, started_at TEXT NOT NULL, host TEXT NOT NULL, command TEXT NOT NULL, cwd TEXT NOT NULL, \
         wall_s REAL NOT NULL, exit INTEGER NOT NULL, peak_rss_mb REAL, target_dir TEXT, target_before_mb REAL, target_after_mb REAL)",
        [],
    )?;
    Ok(())
}

pub fn insert(l: &Ledger, r: &BuildRec) -> crate::Result<()> {
    l.conn.execute(
        "INSERT INTO builds(id, started_at, host, command, cwd, wall_s, exit, peak_rss_mb, target_dir, target_before_mb, target_after_mb) VALUES(?,?,?,?,?,?,?,?,?,?,?)",
        rusqlite::params![r.id, r.started_at, r.host, r.command, r.cwd, r.wall_s, r.exit, r.peak_rss_mb, r.target_dir, r.target_before_mb, r.target_after_mb],
    )?;
    Ok(())
}

/// Every recorded build, oldest first. A ledger with no `builds` table (never recorded to) answers an empty list.
pub fn all(l: &Ledger) -> crate::Result<Vec<BuildRec>> {
    let has: i64 = l.conn.query_row("SELECT count(*) FROM sqlite_master WHERE type='table' AND name='builds'", [], |r| r.get(0))?;
    if has == 0 {
        return Ok(vec![]);
    }
    let mut st = l.conn.prepare("SELECT id, started_at, host, command, cwd, wall_s, exit, peak_rss_mb, target_dir, target_before_mb, target_after_mb FROM builds ORDER BY started_at, id")?;
    let rows = st.query_map([], |r| {
        Ok(BuildRec { id: r.get(0)?, started_at: r.get(1)?, host: r.get(2)?, command: r.get(3)?, cwd: r.get(4)?, wall_s: r.get(5)?, exit: r.get(6)?, peak_rss_mb: r.get(7)?, target_dir: r.get(8)?, target_before_mb: r.get(9)?, target_after_mb: r.get(10)? })
    })?;
    Ok(rows.collect::<std::result::Result<_, _>>()?)
}

#[cfg(unix)]
fn children_peak_mb() -> Option<f64> {
    // SAFETY: getrusage fills the struct we own; RUSAGE_CHILDREN is the largest resident set of any waited-for child
    let mut ru: libc::rusage = unsafe { std::mem::zeroed() };
    if unsafe { libc::getrusage(libc::RUSAGE_CHILDREN, &mut ru) } != 0 {
        return None;
    }
    let kb = ru.ru_maxrss as f64;
    // Linux reports kilobytes, macOS bytes
    Some(if cfg!(target_os = "macos") { kb / 1048576.0 } else { kb / 1024.0 })
}
#[cfg(not(unix))]
fn children_peak_mb() -> Option<f64> {
    None
}

/// Run `argv`, wait, and measure. The command's own exit code is kept (a signal death is recorded as 128+signal on unix, -1 elsewhere).
pub fn run_and_measure(argv: &[String], target: Option<&Path>, host: &str) -> crate::Result<BuildRec> {
    let (prog, args) = argv.split_first().ok_or_else(|| crate::Error::Batch("record: no command given".into()))?;
    let before = target.map(crate::disk::dir_size_mb);
    let started_at = crate::logfmt::Ts::now_utc().iso();
    let t0 = Instant::now();
    let status = std::process::Command::new(prog).args(args).status()?;
    let wall_s = t0.elapsed().as_secs_f64();
    let after = target.map(crate::disk::dir_size_mb);
    #[cfg(unix)]
    let exit = {
        use std::os::unix::process::ExitStatusExt;
        status.code().map(i64::from).or_else(|| status.signal().map(|s| 128 + s as i64)).unwrap_or(-1)
    };
    #[cfg(not(unix))]
    let exit = status.code().map(i64::from).unwrap_or(-1);
    let id = format!("build-{}-{}", started_at.replace([':', '-', 'T', 'Z', '.'], ""), std::process::id());
    Ok(BuildRec {
        id,
        started_at,
        host: host.to_string(),
        command: argv.join(" "),
        cwd: std::env::current_dir().map(|p| p.display().to_string()).unwrap_or_default(),
        wall_s,
        exit,
        peak_rss_mb: children_peak_mb(),
        target_dir: target.map(|p| p.display().to_string()),
        target_before_mb: before,
        target_after_mb: after,
    })
}

/// The folders directly under each root, largest first, with the days since anything in them changed (the newest change of the folder
/// itself and its first level: a cheap read of "last used", not a walk of the whole tree).
pub fn largest_targets(roots: &[String], top: usize) -> Vec<TargetInfo> {
    let mut v = Vec::new();
    for r in roots {
        for e in std::fs::read_dir(r).into_iter().flatten().flatten() {
            let p = e.path();
            // a link is the same bytes as what it points to: counted once, under the real folder
            if !p.is_dir() || std::fs::symlink_metadata(&p).map(|m| m.file_type().is_symlink()).unwrap_or(true) {
                continue;
            }
            let mut newest = std::fs::metadata(&p).and_then(|m| m.modified()).ok();
            for c in std::fs::read_dir(&p).into_iter().flatten().flatten() {
                if let Ok(m) = c.metadata().and_then(|m| m.modified()) {
                    newest = Some(newest.map_or(m, |n| n.max(m)));
                }
            }
            let idle_days = newest.and_then(|t| t.elapsed().ok()).map(|d| d.as_secs_f64() / 86400.0).unwrap_or(0.0);
            v.push(TargetInfo { path: p.display().to_string(), mb: crate::disk::dir_size_mb(&p), idle_days });
        }
    }
    v.sort_by(|a, b| b.mb.partial_cmp(&a.mb).unwrap_or(std::cmp::Ordering::Equal));
    v.truncate(top);
    v
}

fn median(v: &mut [f64]) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = v.len();
    if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 }
}

/// A command's identity for grouping: the program and its first three words (`cargo test -p mr-server`).
fn key(cmd: &str) -> String {
    cmd.split_whitespace().take(4).collect::<Vec<_>>().join(" ")
}

fn plain(mb: f64) -> String {
    if mb >= 1024.0 { format!("{:.1} GB", mb / 1024.0) } else { format!("{mb:.0} MB") }
}

/// The three costliest recorded commands by total wall time, each with its evidence.
pub fn advise_builds(recs: &[BuildRec]) -> Vec<Advice> {
    let mut groups: Vec<(String, Vec<&BuildRec>)> = Vec::new();
    for r in recs {
        let k = key(&r.command);
        match groups.iter_mut().find(|g| g.0 == k) {
            Some(g) => g.1.push(r),
            None => groups.push((k, vec![r])),
        }
    }
    groups.sort_by(|a, b| {
        let ta: f64 = a.1.iter().map(|r| r.wall_s).sum();
        let tb: f64 = b.1.iter().map(|r| r.wall_s).sum();
        tb.partial_cmp(&ta).unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut out = Vec::new();
    for (k, g) in groups.iter().take(3) {
        let mut w: Vec<f64> = g.iter().map(|r| r.wall_s).collect();
        let total: f64 = w.iter().sum();
        let max = w.iter().cloned().fold(0.0, f64::max);
        let med = median(&mut w);
        let mut ev = vec![format!("{} recorded run(s): median {med:.0} s, longest {max:.0} s, total {:.1} min", g.len(), total / 60.0)];
        let peaks: Vec<f64> = g.iter().filter_map(|r| r.peak_rss_mb).collect();
        if let Some(p) = peaks.iter().cloned().reduce(f64::max) {
            ev.push(format!("peak memory {} (largest process of the command)", plain(p)));
        }
        let grew: Vec<f64> = g.iter().filter_map(|r| Some(r.target_after_mb? - r.target_before_mb?)).collect();
        if let Some(gmax) = grew.iter().cloned().reduce(f64::max) {
            ev.push(format!("target folder grew by up to {} in one run", plain(gmax.max(0.0))));
        }
        let failed = g.iter().filter(|r| r.exit != 0).count();
        if failed > 0 {
            ev.push(format!("{failed} of {} exited non-zero", g.len()));
        }
        out.push(Advice {
            rule: "advise.build-slow",
            subject: k.clone(),
            move_line: "split the command (one crate or test binary at a time), or share one target folder so it is not rebuilt cold".into(),
            evidence: ev,
            minutes: Minutes::Unknown("recorded wall time is a cost, not a measured saving".into()),
            confidence: if g.len() >= 3 { "medium" } else { "low" },
        });
    }
    out
}

/// Target folders of 5 GB and up (the three largest), with size and last use. It names the tidy command; it applies nothing.
pub fn advise_targets(t: &[TargetInfo]) -> Vec<Advice> {
    t.iter()
        .filter(|x| x.mb >= 5.0 * 1024.0)
        .take(3)
        .map(|x| Advice {
            rule: "advise.target-size",
            subject: x.path.clone(),
            move_line: "if the work is finished: gatetrain tidy --config <hosts.toml> --class targets (a plan first; add --apply to remove)".into(),
            evidence: vec![format!("{} on disk, idle {:.1} days (newest change in the folder or its first level)", format!("{:.1} GB", x.mb / 1024.0), x.idle_days)],
            minutes: Minutes::None,
            confidence: "medium",
        })
        .collect()
}

/// Steps red in one run and green in another on the same commit.
pub fn advise_flaky(rows: &[FlakyRow]) -> Vec<Advice> {
    rows.iter()
        .map(|(name, sha, green, red)| Advice {
            rule: "advise.flaky",
            subject: name.clone(),
            move_line: "find the cause (`gatetrain diagnose`), or quarantine the step; a retry hides it".into(),
            evidence: vec![format!("{green} green and {red} red finished run(s) on commit {}", sha.as_deref().map(|s| &s[..s.len().min(10)]).unwrap_or("unknown"))],
            minutes: Minutes::Unknown("a red costs a rerun of the chain; the count of reds is in `metrics`".into()),
            confidence: "medium",
        })
        .collect()
}
