//! The process owner (PROC-1): every child trew starts, a command check, an
//! import or git, runs here through crumbkit-process, in a process group of
//! its own with a deadline and output limits. A timeout kills the whole
//! group, and so does a SIGINT, SIGTERM or SIGHUP to trew once
//! `trew::cli::run` has installed crumbkit-process's forwarder.

use std::io;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

use crumbkit_process::{Capture, Escalation, Outcome, RunError, RunOptions, Signal, Status};

/// The most bytes of each stream that a check or an import may print. A
/// child that prints more is stopped, and its check reads as not run.
pub(crate) const OUTPUT_LIMIT: usize = 1024 * 1024;

/// The time a child has to exit after SIGTERM before the group is killed.
const TERMINATE_GRACE: Duration = Duration::from_secs(2);

/// How a child ended.
#[derive(Debug)]
pub(crate) enum Ended {
    /// The child exited, with `Some(code)`, or a signal ended it, with
    /// `None`.
    Exited {
        /// The exit code, or `None` after a signal.
        code: Option<i32>,
        /// What it printed on standard output.
        stdout: Vec<u8>,
        /// What it printed on standard error.
        stderr: Vec<u8>,
    },
    /// The child outlived its timeout, and the group was stopped.
    TimedOut,
    /// The child printed more than [`OUTPUT_LIMIT`] on one stream, and the
    /// group was stopped.
    OverLimit,
    /// The child could not be started.
    NotStarted(io::Error),
    /// The run failed after the child started.
    Failed(io::Error),
}

/// Runs `script` with `sh -c` in `root`, for at most `timeout`: the operation "run a check or an import".
///
/// - Program: `sh`, found on the `PATH` trew inherits.
/// - Arguments: one shell string, by definition. The script comes from
///   standards.toml or a file it adopts, which the repository's own authors
///   write and review as they do its build scripts, so trew trusts it as
///   much as the repository it checks.
/// - Environment: the child inherits trew's whole environment, as a build
///   script does.
/// - Streams and deadline: standard input is the null device; each of standard
///   output and standard error is kept up to [`OUTPUT_LIMIT`] bytes, and a
///   child that prints more is stopped; the deadline is `timeout`.
/// - End: crumbkit-process sends the child's process group SIGTERM at the
///   deadline or the limit, then SIGKILL after two seconds, and reaps it.
///   When trew itself receives SIGINT, SIGTERM or SIGHUP, the forwarder
///   that `trew::cli::run` installs sends the group that signal, then
///   SIGKILL after one second, and trew ends as the signal would end it.
///   The exit code is read from the wait status. A check may leave any file
///   it wrote in `root`; trew removes nothing.
pub(crate) fn shell(root: &Path, script: &str, timeout: Duration) -> Ended {
    #[expect(
        clippy::disallowed_methods,
        reason = "PROC-1: process.rs is the process owner"
    )]
    let mut command = Command::new("sh");
    command.arg("-c").arg(script).current_dir(root);
    run(command, timeout, OUTPUT_LIMIT)
}

/// Runs git with `args` in `root` and returns its trimmed standard output,
/// or `None` when git is missing, fails or prints something that is not
/// text: the operation "read the repository's commit".
///
/// - Program: `git`, found on the `PATH` trew inherits.
/// - Arguments: `-C root` and `args`, separate values that only trew's own
///   code passes.
/// - Environment: the child inherits trew's whole environment, so git reads
///   its usual configuration.
/// - Streams and deadline: standard input is the null device; each stream is kept up
///   to 64 KiB; the deadline is 30 seconds.
/// - End: as for [`shell`]. git only reads, so it leaves nothing behind.
pub(crate) fn git(root: &Path, args: &[&str]) -> Option<String> {
    #[expect(
        clippy::disallowed_methods,
        reason = "PROC-1: process.rs is the process owner"
    )]
    let mut command = Command::new("git");
    command.arg("-C").arg(root).args(args);
    match run(command, Duration::from_secs(30), 64 * 1024) {
        Ended::Exited {
            code: Some(0),
            stdout,
            ..
        } => String::from_utf8(stdout)
            .ok()
            .map(|text| text.trim().to_owned()),
        Ended::Exited { .. }
        | Ended::TimedOut
        | Ended::OverLimit
        | Ended::NotStarted(_)
        | Ended::Failed(_) => None,
    }
}

/// Runs `command` within `timeout`, keeping at most `limit` bytes of each
/// stream.
fn run(command: Command, timeout: Duration, limit: usize) -> Ended {
    #[expect(
        clippy::disallowed_methods,
        reason = "BASE-5: process.rs owns the deadlines of its children"
    )]
    let now = Instant::now();
    let options = RunOptions::new()
        .stdout(Capture::whole(limit))
        .stderr(Capture::whole(limit))
        .deadline(now + timeout)
        .escalation(Escalation::default().step(Signal::Terminate, TERMINATE_GRACE));
    let finished = match crumbkit_process::run(command, &options) {
        Ok(finished) => finished,
        Err(RunError::Start(error)) => return Ended::NotStarted(error),
        Err(RunError::Run(error)) => return Ended::Failed(error),
        Err(error) => return Ended::Failed(io::Error::other(error.to_string())),
    };
    match finished.outcome() {
        Outcome::TimedOut => Ended::TimedOut,
        Outcome::Stopped(_) => Ended::OverLimit,
        Outcome::Ended(status) => {
            let code = match status {
                Status::Code(code) => Some(code),
                Status::Signal(_) => None,
                _ => None,
            };
            let (stdout, stderr) = finished.into_output();
            Ended::Exited {
                code,
                stdout: stdout.into_bytes(),
                stderr: stderr.into_bytes(),
            }
        }
        _ => Ended::Failed(io::Error::other(
            "the child ended in a way trew does not know",
        )),
    }
}
