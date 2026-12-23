//! The `trew` binary. It starts trew's usage log, reads the process's
//! arguments, directory, clock and environment once and passes them to
//! `trew_cli::run_from`.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    // The guard writes this run's line to trew's usage log when `main`
    // returns, after trew's output is flushed. It starts before parsing, so
    // a refused command line also leaves a line. TREW_USAGE_LOG=off turns
    // the log off.
    let _log = crumbkit_usage::start();
    #[expect(
        clippy::disallowed_methods,
        reason = "BASE-6: main.rs is the entry point, which reads the environment once"
    )]
    let vars: Vec<(OsString, OsString)> = std::env::vars_os().collect();
    #[expect(
        clippy::disallowed_methods,
        reason = "BASE-6: main.rs is the entry point, which reads the directory once"
    )]
    let dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    #[expect(
        clippy::disallowed_methods,
        reason = "BASE-5: main.rs is the entry point, which reads the clock once"
    )]
    let now = jiff::Timestamp::now();
    trew_cli::run_from(
        std::env::args_os(),
        &trew_cli::Environment::new(&dir, now, vars),
    )
}
