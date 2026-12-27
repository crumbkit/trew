//! trew's `self` commands, which read trew's usage log through
//! crumbkit-usage.

use std::process::ExitCode;

use clap::Subcommand;
use crumbkit_usage::{
    SELF_FIGURES_LIST, SELF_RUNS_LIST, SelfFigures, SelfRuns, SelfRunsExport, SelfUsage,
};

use super::TOOL;

/// The commands that review trew itself, from its usage log.
#[derive(Debug, Subcommand)]
pub(super) enum SelfCommand {
    /// Report the patterns in trew's usage log where callers waste effort.
    Usage(SelfUsage),
    /// Work with the figures of each command in trew's usage log.
    Figures {
        /// What to do with the figures.
        #[command(subcommand)]
        command: FiguresCommand,
    },
    /// Work with each run in trew's usage log.
    Runs {
        /// What to do with the runs.
        #[command(subcommand)]
        command: RunsCommand,
    },
}

/// The commands for the figures in trew's usage log.
#[derive(Debug, Subcommand)]
pub(super) enum FiguresCommand {
    /// List the figures of each command in trew's usage log.
    List(SelfFigures),
}

/// The commands for the runs in trew's usage log.
#[derive(Debug, Subcommand)]
pub(super) enum RunsCommand {
    /// List each run in trew's usage log, grouped by session.
    List(SelfRuns),
    /// Print the records of trew's usage log after a run, oldest first.
    Export(SelfRunsExport),
}

/// Runs one of trew's `self` commands, which read trew's usage log through
/// crumbkit-usage, and returns the process's exit code.
pub(super) fn self_command(mut run: crumbkit::Run, command: SelfCommand) -> ExitCode {
    match command {
        SelfCommand::Usage(args) => {
            let result = Ok::<_, crumbkit::Error>(crumbkit_usage::findings(&mut run, &TOOL, &args));
            crumbkit::finish(run, crumbkit_usage::SELF_USAGE, result)
        }
        SelfCommand::Figures {
            command: FiguresCommand::List(args),
        } => {
            let result = Ok::<_, crumbkit::Error>(crumbkit_usage::figures(&mut run, &TOOL, &args));
            crumbkit::finish(run, SELF_FIGURES_LIST, result)
        }
        SelfCommand::Runs {
            command: RunsCommand::List(args),
        } => {
            let result = Ok::<_, crumbkit::Error>(crumbkit_usage::runs(&mut run, &TOOL, &args));
            crumbkit::finish(run, SELF_RUNS_LIST, result)
        }
        SelfCommand::Runs {
            command: RunsCommand::Export(args),
        } => crumbkit_usage::export(run, &args),
    }
}
