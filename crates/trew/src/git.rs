//! The git facts a report carries, which are the commit, when it was made
//! and whether a tracked file differs from it, the files that a word
//! limit counts, the files that imply Dependabot ecosystems, and the
//! workflows and rotation scripts that a secrets check reads. This is the
//! one module that starts a process: git, with
//! arguments this module writes, through crumbkit-process.

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crumbkit_process::{Escalation, Git, GitOutput, Signal};
use jiff::Timestamp;

use crate::About;

#[cfg(test)]
mod tests;

/// The time git has to answer before it is stopped.
const DEADLINE: Duration = Duration::from_secs(30);

/// The most bytes of standard output that trew keeps from git, and the most
/// bytes of the end of standard error.
const OUTPUT_LIMIT: usize = 64 * 1024;

/// The most bytes that trew keeps from git when it lists files, room for
/// tens of thousands of paths of one name.
const LIST_LIMIT: usize = 4 * 1024 * 1024;

/// The time git has to exit after SIGTERM before its group is killed.
const TERMINATE_GRACE: Duration = Duration::from_secs(2);

impl About {
    /// Returns the facts with the commit that `HEAD` names in `root`, when
    /// it was made and whether a tracked file differs from it. Outside a
    /// git repository, without git, or when `git status` fails, the commit
    /// stays `None`, so a report never calls a tree clean that git did not
    /// read.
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
        let Some(status) = git(root, &["status", "--porcelain", "--untracked-files=no"]) else {
            return self;
        };
        self.committed = git(root, &["log", "-1", "--format=%ct", &commit])
            .and_then(|seconds| seconds.parse::<i64>().ok())
            .and_then(|seconds| Timestamp::from_second(seconds).ok());
        self.uncommitted = !status.is_empty();
        self.commit = Some(commit);
        self
    }
}

/// Returns each file named `name`, at any depth under `folder`, that git
/// tracks or would add, relative to `folder` and in path order, or `None`
/// when git cannot list them. A tracked file may be missing from the
/// checkout. `name` is a file name that holds none of `*`, `?`, `[`, `]`
/// and `\`, which git would read as a pattern.
pub(crate) fn files_named(folder: &Path, name: &str) -> Option<BTreeSet<PathBuf>> {
    let pathspec = format!(":(glob)**/{name}");
    let args = [
        "ls-files",
        "-z",
        "--cached",
        "--others",
        "--exclude-standard",
        "--",
        &pathspec,
    ];
    let listed = run(folder, &args, LIST_LIMIT)?;
    Some(
        listed
            .split(|byte| *byte == 0)
            .filter(|path| !path.is_empty())
            .map(|path| PathBuf::from(OsStr::from_bytes(path)))
            .collect(),
    )
}

/// Returns every file under `folder` that git tracks or would add,
/// relative to `folder` and in path order, or `None` when git cannot list
/// them. A tracked file may be missing from the checkout.
pub(crate) fn files_under(folder: &Path) -> Option<BTreeSet<PathBuf>> {
    let args = [
        "ls-files",
        "-z",
        "--cached",
        "--others",
        "--exclude-standard",
    ];
    let listed = run(folder, &args, LIST_LIMIT)?;
    Some(
        listed
            .split(|byte| *byte == 0)
            .filter(|path| !path.is_empty())
            .map(|path| PathBuf::from(OsStr::from_bytes(path)))
            .collect(),
    )
}

/// Returns every file under `folder` that git's index holds, relative to
/// `folder` and in path order, or `None` when git cannot list them. A file
/// that was never added is not one of them, and a listed file may be
/// missing from the checkout.
pub(crate) fn files_committed(folder: &Path) -> Option<BTreeSet<PathBuf>> {
    let listed = run(folder, &["ls-files", "-z", "--cached"], LIST_LIMIT)?;
    Some(
        listed
            .split(|byte| *byte == 0)
            .filter(|path| !path.is_empty())
            .map(|path| PathBuf::from(OsStr::from_bytes(path)))
            .collect(),
    )
}

/// Runs git with `args` in `root` and returns its trimmed standard output,
/// or `None` when [`run`] does or git prints something that is not text.
fn git(root: &Path, args: &[&str]) -> Option<String> {
    String::from_utf8(run(root, args, OUTPUT_LIMIT)?)
        .ok()
        .map(|text| text.trim().to_owned())
}

/// Runs git with `args` in `root` and returns its standard output, or
/// `None` when git is missing, fails, outlives its deadline or prints more
/// than `limit` bytes on standard output: the operations "read the
/// repository's commit", "list the files of one name" and "list every file"
/// (PROC-2).
///
/// - Program: `git`, found on the `PATH` trew inherits.
/// - Arguments: `-C root` and `args`, separate values that only this
///   module's own code passes; no shell reads them. The one value from a
///   file is the name that [`files_named`] puts in a pathspec after `--`.
/// - Environment: the child inherits trew's whole environment, so git reads
///   its usual configuration, and an inherited `GIT_DIR` or other `GIT_*`
///   variable reaches git too. Two kinds of variable are added:
///   `GIT_OPTIONAL_LOCKS=0`, so `git status` takes no index lock, and
///   crumbkit-process's [`QUIET`](crumbkit_process::QUIET) variables, which
///   make most password questions fail at once. The deadline bounds the
///   rest, such as a credential helper's.
/// - Streams and deadline: standard input is the null device; standard
///   output is kept up to `limit` bytes and the last 64 KiB of standard
///   error; the deadline is 30 seconds.
/// - End: crumbkit-process starts git in a process group of its own, sends
///   the group SIGTERM at the deadline or when standard output passes
///   `limit`, then SIGKILL after two seconds, and reaps it. git only reads
///   and takes no lock, so it leaves nothing behind. A Ctrl-C or SIGTERM
///   sent to trew does not reach git's group, so git can outlive trew by up
///   to its 30-second deadline; that is accepted because git only reads and
///   then exits.
fn run(root: &Path, args: &[&str], limit: usize) -> Option<Vec<u8>> {
    output(&settings(root, limit), args)
}

/// Returns the settings of one run of git in `root` that keeps `limit`
/// bytes of standard output, with its deadline 30 seconds from now.
fn settings(root: &Path, limit: usize) -> Git {
    #[expect(
        clippy::disallowed_methods,
        reason = "BASE-5: git.rs owns the deadline of its child"
    )]
    let now = Instant::now();
    Git::new()
        .dir(root)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .stdout_limit(limit)
        .stderr_limit(OUTPUT_LIMIT)
        .deadline(now + DEADLINE)
        .escalation(Escalation::default().step(Signal::Terminate, TERMINATE_GRACE))
}

/// Runs `git` with `args` and returns its standard output when it exited
/// with 0, or `None` when it could not start, failed, outlived its deadline
/// or printed past its stdout limit, even when it exited with 0 first.
fn output(git: &Git, args: &[&str]) -> Option<Vec<u8>> {
    git.run(args)
        .ok()
        .filter(GitOutput::success)
        .map(|output| output.stdout)
}
