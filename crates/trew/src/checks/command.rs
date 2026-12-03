//! The `command` check kind, which runs a shell command and passes when it
//! exits with 0.

use std::time::Duration;

use crate::process::{self, Ended};
use crate::{Check, CheckContext, CheckKind, Code, ExtensionError, Outcome, Rule};

#[cfg(test)]
mod tests;

/// The most lines of a failed command's output that its rule keeps.
pub(crate) const TAIL_LINES: usize = 20;

/// Runs `command` with `sh -c` from the repository's root. It passes when
/// the command exits with 0 and fails otherwise, keeping the last 20 lines
/// of what it printed. A command that cannot start, which sh reports with
/// 126 or 127, outlives `timeout_s`
/// (600 seconds unless set) or prints more than 1 MiB on one stream does
/// not run: its rule is `unreadable`, and the whole process group is
/// stopped.
#[derive(Clone, Copy, Debug, Default)]
pub struct CommandCheck;

impl CheckKind for CommandCheck {
    fn name(&self) -> &str {
        "command"
    }

    fn validate(&self, params: &toml::Table) -> Result<(), String> {
        for (key, value) in params {
            match (key.as_str(), value) {
                ("command", toml::Value::String(command)) if !command.trim().is_empty() => {}
                ("command", _) => return Err("`command` must be a shell command".to_owned()),
                ("timeout_s", toml::Value::Integer(seconds)) if *seconds > 0 => {}
                ("timeout_s", _) => {
                    return Err("`timeout_s` must be a whole number of seconds above 0".to_owned());
                }
                (other, _) => return Err(format!("a command check has no key `{other}`")),
            }
        }
        if params.contains_key("command") {
            Ok(())
        } else {
            Err("a command check needs `command`".to_owned())
        }
    }

    fn describe(&self, check: &Check) -> String {
        check
            .params
            .get("command")
            .and_then(toml::Value::as_str)
            .unwrap_or_default()
            .to_owned()
    }

    fn run(
        &self,
        check: &Check,
        _rule: &Rule,
        context: &CheckContext<'_>,
    ) -> Result<Outcome, ExtensionError> {
        let script = self.describe(check);
        let timeout = timeout_of(&check.params, context.default_timeout);
        Ok(match process::shell(context.root, &script, timeout) {
            Ended::Exited { code: Some(0), .. } => Outcome::Pass,
            // sh exits with 126 when it finds the program and cannot run
            // it, and with 127 when it does not find it.
            Ended::Exited {
                code: Some(code @ (126 | 127)),
                stderr,
                ..
            } => not_run(
                "not_started",
                format!(
                    "the command could not start, and sh exited with {code}: {}",
                    output_tail(&String::from_utf8_lossy(&stderr), 1)
                ),
            ),
            Ended::Exited {
                code,
                stdout,
                stderr,
            } => Outcome::Fail {
                output: failed_output(code, &stdout, &stderr),
            },
            Ended::TimedOut => not_run(
                "timeout",
                format!(
                    "the command ran for longer than {} seconds and was stopped",
                    timeout.as_secs()
                ),
            ),
            Ended::OverLimit => not_run(
                "output_limit",
                format!(
                    "the command printed more than {} bytes on one stream and was stopped",
                    process::OUTPUT_LIMIT
                ),
            ),
            Ended::NotStarted(error) => not_run(
                "not_started",
                format!("the command could not start: {error}"),
            ),
            Ended::Failed(error) => not_run(
                "not_started",
                format!("the command could not be run: {error}"),
            ),
        })
    }
}

/// Returns the timeout that `params` sets in `timeout_s`, or `default`.
pub(crate) fn timeout_of(params: &toml::Table, default: Duration) -> Duration {
    params
        .get("timeout_s")
        .and_then(toml::Value::as_integer)
        .and_then(|seconds| u64::try_from(seconds).ok())
        .map_or(default, Duration::from_secs)
}

/// Returns a not-run outcome with the code `trew::checks::<reason>`.
fn not_run(reason: &str, message: String) -> Outcome {
    Outcome::NotRun {
        code: Code::trew("checks", reason),
        message,
    }
}

/// Returns what a failed command printed, its last lines, after a line that
/// says how it ended.
fn failed_output(code: Option<i32>, stdout: &[u8], stderr: &[u8]) -> String {
    let ended = code.map_or_else(
        || "the command was ended by a signal".to_owned(),
        |code| format!("the command exited with {code}"),
    );
    let mut text = String::from_utf8_lossy(stdout).into_owned();
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(&String::from_utf8_lossy(stderr));
    let tail = output_tail(&text, TAIL_LINES);
    if tail.is_empty() {
        ended
    } else {
        format!("{ended}\n{tail}")
    }
}

/// Returns the last `lines` lines of `text`, without a final line feed.
pub(crate) fn output_tail(text: &str, lines: usize) -> String {
    let all: Vec<&str> = text.trim_end_matches('\n').lines().collect();
    let skip = all.len().saturating_sub(lines);
    all.iter()
        .skip(skip)
        .copied()
        .collect::<Vec<_>>()
        .join("\n")
}
