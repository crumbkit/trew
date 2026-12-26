use std::path::Path;

use crumbkit_process::Git;

use super::{output, settings};

/// Returns settings that run `/bin/sh` in place of git, with no folder, so
/// a test's arguments reach the shell as `-c <script>`.
fn shell(limit: usize) -> Git {
    Git::new().program("/bin/sh").stdout_limit(limit)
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
fn output_past_the_limit_returns_nothing_even_when_git_exits_with_0() {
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

#[test]
fn the_settings_of_every_run_carry_a_deadline_and_the_limit() {
    let settings = format!("{:?}", settings(Path::new("/"), 9));
    assert!(settings.contains("deadline: Some("), "{settings}");
    assert!(settings.contains("stdout: 9,"), "{settings}");
    assert!(settings.contains("stderr: 9,"), "{settings}");
}
