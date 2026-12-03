//! The command line must start on every platform. On Windows the main thread has a 1 MB stack and the command tree (one enum with
//! every subcommand) overflowed it before a single command ran: `gatetrain --version` died with "has overflowed its stack".
use std::process::Command;

fn gt() -> Command {
    Command::new(env!("CARGO_BIN_EXE_gatetrain"))
}

#[test]
fn version_and_help_start_without_overflowing_the_stack() {
    for args in [&["--version"][..], &["--help"][..], &["tidy", "--help"][..], &["check", "--help"][..]] {
        let o = gt().args(args).output().unwrap();
        assert!(o.status.success(), "gatetrain {args:?} failed: {}", String::from_utf8_lossy(&o.stderr));
    }
}
