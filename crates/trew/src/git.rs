//! The git facts a report carries: the commit, when it was made, and
//! whether a tracked file differs from it. This is the one module that
//! starts a process: git, with fixed arguments, through crumbkit-process.

use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

use crumbkit_process::{Capture, Escalation, Outcome, RunOptions, Signal, Status};
use jiff::Timestamp;

use crate::About;

/// The time git has to answer before it is stopped.
const DEADLINE: Duration = Duration::from_secs(30);

/// The most bytes of each stream that trew keeps from git.
const OUTPUT_LIMIT: usize = 64 * 1024;

/// The time git has to exit after SIGTERM before its group is killed.
const TERMINATE_GRACE: Duration = Duration::from_secs(2);

impl About {
    /// Returns the facts with the commit that `HEAD` names in `root`, when
    /// it was made and whether a tracked file differs from it. Outside a
    /// git repository, or without git, the commit stays `None`.
    #[must_use]
    pub fn read_git(mut self, root: &Path) -> Self {
        let commit = git(root, &["rev-parse", "--verify", "HEAD"]).filter(|commit| {
            matches!(commit.len(), 40 | 64)
                && commit
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        });
        let Some(commit) = commit else {
            return self;
        };
        self.committed = git(root, &["log", "-1", "--format=%ct", &commit])
            .and_then(|seconds| seconds.parse::<i64>().ok())
            .and_then(|seconds| Timestamp::from_second(seconds).ok());
        self.uncommitted = git(root, &["status", "--porcelain", "--untracked-files=no"])
            .is_some_and(|status| !status.is_empty());
        self.commit = Some(commit);
        self
    }
}

/// Runs git with `args` in `root` and returns its trimmed standard output,
/// or `None` when git is missing, fails, outlives its deadline or prints
/// something that is not text: the operation "read the repository's
/// commit" (PROC-2).
///
/// - Program: `git`, found on the `PATH` trew inherits.
/// - Arguments: `-C root` and `args`, separate values that only this
///   module's own code passes; no shell reads them.
/// - Environment: the child inherits trew's whole environment, so git reads
///   its usual configuration.
/// - Streams and deadline: standard input is the null device; each stream
///   is kept up to 64 KiB; the deadline is 30 seconds.
/// - End: crumbkit-process starts git in a process group of its own, sends
///   the group SIGTERM at the deadline or the output limit, then SIGKILL
///   after two seconds, and reaps it. git only reads, so it leaves nothing
///   behind. A Ctrl-C or SIGTERM sent to trew does not reach git's group,
///   so git can outlive trew by up to its 30-second deadline; that is
///   accepted because git only reads and then exits.
fn git(root: &Path, args: &[&str]) -> Option<String> {
    #[expect(
        clippy::disallowed_methods,
        reason = "PROC-1: git.rs is the process owner"
    )]
    let mut command = Command::new("git");
    command.arg("-C").arg(root).args(args);
    #[expect(
        clippy::disallowed_methods,
        reason = "BASE-5: git.rs owns the deadline of its child"
    )]
    let now = Instant::now();
    let options = RunOptions::new()
        .stdout(Capture::whole(OUTPUT_LIMIT))
        .stderr(Capture::whole(OUTPUT_LIMIT))
        .deadline(now + DEADLINE)
        .escalation(Escalation::default().step(Signal::Terminate, TERMINATE_GRACE));
    let finished = crumbkit_process::run(command, &options).ok()?;
    match finished.outcome() {
        Outcome::Ended(Status::Code(0)) => {
            let (stdout, _) = finished.into_output();
            String::from_utf8(stdout.into_bytes())
                .ok()
                .map(|text| text.trim().to_owned())
        }
        Outcome::Ended(_) | Outcome::TimedOut | Outcome::Stopped(_) | _ => None,
    }
}
