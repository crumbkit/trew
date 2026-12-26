use std::path::Path;
use std::time::{Duration, Instant};

use crumbkit_process::Git;

use super::{output, settings};

/// Returns settings that run `/bin/sh` in place of git, with no folder, so
/// a test's arguments reach the shell as `-c <script>`, and a deadline that
/// fails a hung script.
fn shell(limit: usize) -> Git {
    #[expect(clippy::disallowed_methods, reason = "the test bounds its own child")]
    let now = Instant::now();
    Git::new()
        .program("/bin/sh")
        .stdout_limit(limit)
        .deadline(now + Duration::from_secs(10))
}

#[test]
fn a_run_that_exits_with_0_returns_what_git_printed() {
    let printed = output(&shell(64), &["-c", "printf abc"]);
    assert_eq!(printed.as_deref(), Some(&b"abc"[..]));
}

#[test]
fn a_run_that_exits_with_another_status_returns_nothing() {
    assert_eq!(output(&shell(64), &["-c", "printf abc; exit 1"]), None);
}

#[test]
fn a_program_that_cannot_start_returns_nothing() {
    let missing = Git::new().program("/nonexistent/git");
    assert_eq!(output(&missing, &["status"]), None);
}

/// The shell often exits before the run sees the limit pass, the case that
/// crumbkit-process's `ChildFinished::ended` counts as over the limit.
#[test]
fn output_past_the_limit_returns_nothing() {
    assert_eq!(
        output(&shell(10), &["-c", "printf '%0100d' 0; exit 0"]),
        None
    );
}

#[test]
fn git_runs_with_terminal_prompts_and_askpass_turned_off() {
    let script = "printf '%s %s %s %s' \"$GIT_TERMINAL_PROMPT\" \"$GIT_ASKPASS\" \
                  \"$SSH_ASKPASS_REQUIRE\" \"$SSH_ASKPASS\"";
    let printed = output(&shell(64), &["-c", script]);
    assert_eq!(printed.as_deref(), Some(&b"0 false force false"[..]));
}

/// Reads the `Debug` text of crumbkit-process's `Git`, which names the
/// variables, the limits, the deadline and the stop steps.
#[test]
fn the_settings_of_every_run_carry_a_deadline_the_limits_and_no_index_lock() {
    let settings = format!("{:?}", settings(Path::new("/"), 9));
    assert!(settings.contains("deadline: Some("), "{settings}");
    assert!(settings.contains("stdout: 9,"), "{settings}");
    assert!(settings.contains("stderr: 65536,"), "{settings}");
    assert!(settings.contains("\"GIT_OPTIONAL_LOCKS\""), "{settings}");
    assert!(settings.contains("Terminate"), "{settings}");
}
