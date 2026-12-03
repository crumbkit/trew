//! The git facts a report carries: the commit, when it was made, and
//! whether a tracked file differs from it.

use std::path::Path;

use jiff::Timestamp;

use crate::About;
use crate::process;

impl About {
    /// Returns the facts with the commit that `HEAD` names in `root`, when
    /// it was made and whether a tracked file differs from it. Outside a
    /// git repository, or without git, the commit stays `None`.
    #[must_use]
    pub fn read_git(mut self, root: &Path) -> Self {
        let commit = process::git(root, &["rev-parse", "--verify", "HEAD"]).filter(|commit| {
            matches!(commit.len(), 40 | 64)
                && commit
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        });
        let Some(commit) = commit else {
            return self;
        };
        self.committed = process::git(root, &["log", "-1", "--format=%ct", &commit])
            .and_then(|seconds| seconds.parse::<i64>().ok())
            .and_then(|seconds| Timestamp::from_second(seconds).ok());
        self.uncommitted = process::git(root, &["status", "--porcelain", "--untracked-files=no"])
            .is_some_and(|status| !status.is_empty());
        self.commit = Some(commit);
        self
    }
}
