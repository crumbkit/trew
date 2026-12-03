//! The `trew` binary: trew's command line with trew's own extensions.

use std::process::ExitCode;

fn main() -> ExitCode {
    trew::cli::run(trew::Registry::builtin())
}
