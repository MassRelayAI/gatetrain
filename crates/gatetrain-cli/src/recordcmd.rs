//! `gatetrain record [--db L] [--target DIR] -- <command...>`: run one command outside a chain and store its wall time, exit code,
//! peak memory and target-folder growth in the ledger. The command's exit code is the exit code of `record`.
use anyhow::Result;
use clap::Args;
use gatetrain_core::builds;
use gatetrain_core::ledger::Ledger;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Args)]
pub struct RecordArgs {
    /// the ledger to write (created if absent)
    #[arg(long, default_value = "gatetrain.db")]
    db: PathBuf,
    /// the build's target folder, measured before and after (default: CARGO_TARGET_DIR when set)
    #[arg(long)]
    target: Option<PathBuf>,
    /// the host name to store (default: this machine's name)
    #[arg(long)]
    host: Option<String>,
    /// the command, after `--`
    #[arg(last = true, required = true)]
    command: Vec<String>,
}

pub fn run(a: RecordArgs) -> Result<ExitCode> {
    let host = a.host.unwrap_or_else(gatetrain_core::chain::host_name);
    let target = a.target.or_else(|| std::env::var_os("CARGO_TARGET_DIR").map(PathBuf::from)).filter(|p| p.is_dir());
    let r = builds::run_and_measure(&a.command, target.as_deref(), &host)?;
    let l = if a.db.exists() {
        Ledger::open(&a.db)?
    } else {
        let mut l = Ledger::open(&a.db)?;
        l.migrate()?;
        l
    };
    builds::ensure_table(&l)?;
    builds::insert(&l, &r)?;
    let grew = match (r.target_before_mb, r.target_after_mb) {
        (Some(b), Some(x)) => format!(", target {:+.0} MB", x - b),
        _ => String::new(),
    };
    let rss = r.peak_rss_mb.map(|m| format!(", peak {m:.0} MB")).unwrap_or_default();
    eprintln!("record: {} s{rss}{grew}, exit {} -> {}", r.wall_s.round(), r.exit, a.db.display());
    Ok(ExitCode::from(r.exit.clamp(0, 255) as u8))
}
