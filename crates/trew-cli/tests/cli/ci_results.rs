//! scripts/compliance-results.sh, which CI's `compliance` job runs to turn
//! each lane job's result into trew's own results file, and the job's
//! wiring of it and of scripts/language-version.sh into trew's own report.
//! Each refusal has an admitted twin.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

use crate::support::{assert_exit, json_of, trew};

/// The lanes the script, trew's standards.toml and the `needs` of ci.yml's
/// `compliance` job all name.
const LANES: [&str; 2] = ["lane", "contract"];

/// The language-version rules that trew's rust-standards.toml binds and
/// the `language version` step of ci.yml's `compliance` job judges with
/// scripts/language-version.sh.
const LANGUAGE_RULES: [&str; 1] = ["rust-standards/BASE-58"];

/// The repository's root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Runs scripts/compliance-results.sh with `args` from the root.
fn run_script(args: &[&str]) -> Output {
    run_script_with_env(args, &[])
}

/// Runs scripts/compliance-results.sh with `args` from the root, with
/// `env` in its environment beside PATH.
fn run_script_with_env(args: &[&str], env: &[(&str, &str)]) -> Output {
    Command::new("/bin/sh")
        .arg(root().join("scripts/compliance-results.sh"))
        .args(args)
        .current_dir(root())
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .envs(env.iter().copied())
        .output()
        .unwrap()
}

/// Returns the document the script printed for `args`, after checking
/// that it exited with 0.
fn document_of(args: &[&str]) -> Value {
    let output = run_script(args);
    assert_exit(&output, 0);
    serde_json::from_slice(&output.stdout)
        .unwrap_or_else(|error| panic!("{error}: {}", String::from_utf8_lossy(&output.stdout)))
}

/// Returns each way `document` breaks schemas/trew-results-v1.schema.json.
fn schema_problems(document: &Value) -> Vec<String> {
    let text = std::fs::read_to_string(root().join("schemas/trew-results-v1.schema.json")).unwrap();
    let schema: Value = serde_json::from_str(&text).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    validator
        .iter_errors(document)
        .map(|error| format!("{error} at {}", error.instance_path()))
        .collect()
}

/// Checks that the script refused `args`: exit 2, nothing on standard
/// output and a reason on standard error.
fn assert_refused(args: &[&str]) {
    let output = run_script(args);
    assert_exit(&output, 2);
    assert!(output.stdout.is_empty(), "{output:?}");
    assert!(!output.stderr.is_empty(), "{output:?}");
}

/// Returns the state of each row `trew report --json` printed, by rule.
fn states(report: &Value) -> Vec<(String, String)> {
    let mut states: Vec<(String, String)> = report["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            (
                row["rule"].as_str().unwrap().to_owned(),
                row["state"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    states.sort();
    states
}

/// Returns the states of the `local/` rows of `report`, the rules of the
/// lanes, by rule.
fn lane_states(report: &Value) -> Vec<(String, String)> {
    states(report)
        .into_iter()
        .filter(|(rule, _)| rule.starts_with("local/"))
        .collect()
}

#[test]
fn the_script_writes_results_that_the_schema_and_trew_report_accept_for_every_result() {
    let document = document_of(&["lane=success", "contract=failure"]);
    let problems = schema_problems(&document);
    assert!(problems.is_empty(), "{problems:#?}");
    let skipped = document_of(&["lane=skipped", "contract=cancelled"]);
    let problems = schema_problems(&skipped);
    assert!(problems.is_empty(), "{problems:#?}");
    assert_eq!(skipped["rules"][0]["code"], "trew::lanes::skipped");
    assert_eq!(skipped["rules"][1]["code"], "trew::lanes::cancelled");

    let dir = tempfile::tempdir().unwrap();
    let results = dir.path().join("results.json");
    std::fs::write(&results, document.to_string()).unwrap();
    let output = trew(
        &root(),
        &["report", "--results", results.to_str().unwrap(), "--json"],
    );
    assert_exit(&output, 0);
    assert_eq!(
        lane_states(&json_of(&output)),
        [
            ("local/contract".to_owned(), "failing".to_owned()),
            ("local/lane".to_owned(), "current".to_owned()),
        ]
    );

    std::fs::write(&results, skipped.to_string()).unwrap();
    let output = trew(
        &root(),
        &["report", "--results", results.to_str().unwrap(), "--json"],
    );
    assert_exit(&output, 0);
    assert_eq!(
        lane_states(&json_of(&output)),
        [
            ("local/contract".to_owned(), "not_readable".to_owned()),
            ("local/lane".to_owned(), "not_readable".to_owned()),
        ]
    );
}

#[test]
fn the_schema_refuses_the_scripts_output_with_a_result_it_does_not_know() {
    let mut document = document_of(&["lane=success", "contract=success"]);
    assert!(schema_problems(&document).is_empty());
    document["rules"][0]["result"] = Value::from("skipped");
    assert!(!schema_problems(&document).is_empty());
}

#[test]
fn the_script_refuses_an_unknown_lane_and_admits_its_known_twin() {
    assert_refused(&["lane=success", "contract=success", "advisories=success"]);
    document_of(&["lane=success", "contract=success"]);
}

#[test]
fn the_script_refuses_an_unknown_result_and_admits_its_known_twin() {
    assert_refused(&["lane=passed", "contract=success"]);
    document_of(&["lane=success", "contract=success"]);
}

#[test]
fn the_script_refuses_a_missing_lane_and_admits_the_whole_set() {
    assert_refused(&["lane=success"]);
    assert_refused(&["lane=success", "contract="]);
    document_of(&["lane=success", "contract=success"]);
}

#[test]
fn the_script_refuses_a_repeated_lane_and_admits_each_lane_once() {
    assert_refused(&["lane=success", "lane=failure", "contract=success"]);
    document_of(&["lane=success", "contract=success"]);
}

#[test]
fn trews_standards_toml_declares_exactly_the_lanes_the_script_judges() {
    let output = trew(&root(), &["list", "--json"]);
    assert_exit(&output, 0);
    let mut declared: Vec<String> = json_of(&output)["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["rule"].as_str().unwrap().to_owned())
        .collect();
    declared.sort();
    let mut lanes: Vec<String> = LANES.iter().map(|lane| format!("local/{lane}")).collect();
    lanes.sort();
    let mut expected: Vec<String> = lanes
        .iter()
        .cloned()
        .chain(LANGUAGE_RULES.iter().map(|rule| (*rule).to_owned()))
        .collect();
    expected.sort();
    assert_eq!(declared, expected);
    let expected = lanes;
    let document = document_of(&["lane=success", "contract=success"]);
    let mut judged: Vec<String> = document["rules"]
        .as_array()
        .unwrap()
        .iter()
        .map(|rule| rule["id"].as_str().unwrap().to_owned())
        .collect();
    judged.sort();
    assert_eq!(judged, expected);
}

#[test]
fn the_script_ignores_result_variables_it_inherits_and_admits_the_lanes_it_is_given() {
    // A result_<lane> from the environment neither counts as a repeat of the
    // lane nor stands in for a lane the arguments leave out.
    let document = {
        let output = run_script_with_env(
            &["lane=failure", "contract=success"],
            &[("result_lane", "success")],
        );
        assert_exit(&output, 0);
        serde_json::from_slice::<Value>(&output.stdout).unwrap()
    };
    assert_eq!(document["rules"][0]["result"], "fail");
    let output = run_script_with_env(
        &["lane=success"],
        &[("result_contract", "x\", \"injected\": \"y")],
    );
    assert_exit(&output, 2);
    assert!(output.stdout.is_empty(), "{output:?}");
}

/// Returns the events of the `on:` block of a workflow's `text`.
///
/// This reads the workflow as lines because trew has no YAML parser among
/// its dependencies: it handles a block `on:` whose events are keys
/// indented by two spaces, as ci.yml writes them, and misses the inline
/// forms `on: push` and `on: [push]`. A YAML dev-dependency replaces it
/// once a test needs more of the file.
fn workflow_events(text: &str) -> Vec<String> {
    text.lines()
        .skip_while(|line| *line != "on:")
        .skip(1)
        .take_while(|line| line.is_empty() || line.starts_with(' '))
        .filter_map(|line| line.strip_prefix("  "))
        .filter(|line| !line.starts_with(' ') && !line.starts_with('#'))
        .filter_map(|line| line.split(':').next())
        .filter(|event| !event.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Returns the `needs` of the job `job` in a workflow's `text`.
///
/// Like [`workflow_events`], this reads lines: it handles a job key indented
/// by two spaces whose `needs` is a flow list on one line, as ci.yml writes
/// it, and misses a block list. A YAML dev-dependency replaces it once a
/// test needs more of the file.
fn job_needs(text: &str, job: &str) -> Vec<String> {
    let line = job_lines(text, job)
        .into_iter()
        .find_map(|line| line.trim().strip_prefix("needs:"))
        .unwrap_or_else(|| panic!("the job {job} has no needs line"));
    line.trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .split(',')
        .map(|need| need.trim().to_owned())
        .collect()
}

/// Returns the lines of the job `job` in a workflow's `text`: the lines
/// after its key, indented by two spaces, up to the next line indented by
/// less than four. Like [`workflow_events`], this reads lines, not YAML.
fn job_lines<'a>(text: &'a str, job: &str) -> Vec<&'a str> {
    let key = format!("  {job}:");
    text.lines()
        .skip_while(|line| *line != key)
        .skip(1)
        .take_while(|line| line.is_empty() || line.starts_with("    "))
        .collect()
}

/// Returns the lines of the step named `results` in the job `job` of a
/// workflow's `text`, as [`step_lines`] reads them.
fn results_step_lines<'a>(text: &'a str, job: &str) -> Vec<&'a str> {
    step_lines(text, job, "results")
}

/// Returns the lines of the step named `name` in the job `job` of a
/// workflow's `text`, leaving out comment lines: the lines after its
/// `- name: <name>` up to the next line indented no deeper than that one.
/// Like [`workflow_events`], this reads lines, not YAML, and misses a step
/// whose `name` is not its first key.
fn step_lines<'a>(text: &'a str, job: &str, name: &str) -> Vec<&'a str> {
    let lines: Vec<&str> = job_lines(text, job)
        .into_iter()
        .filter(|line| !line.trim_start().starts_with('#'))
        .collect();
    let key = format!("- name: {name}");
    let Some(start) = lines.iter().position(|line| line.trim() == key) else {
        return Vec::new();
    };
    let indent = |line: &str| line.len() - line.trim_start().len();
    let step_indent = indent(lines[start]);
    lines[start + 1..]
        .iter()
        .copied()
        .take_while(|line| line.trim().is_empty() || indent(line) > step_indent)
        .collect()
}

/// Returns the name of the env variable that an env line of `lines` sets
/// to `${{ needs.<lane>.result }}`.
fn result_variable<'a>(lines: &[&'a str], lane: &str) -> Option<&'a str> {
    let value = format!("${{{{ needs.{lane}.result }}}}");
    lines.iter().find_map(|line| {
        let (name, rest) = line.trim().split_once(':')?;
        let is_name =
            !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        (is_name && rest.trim() == value).then_some(name)
    })
}

/// Returns each quoted `"<lane>=..."` argument in `lines`, without quotes.
fn lane_arguments(lines: &[&str], lane: &str) -> Vec<String> {
    let open = format!("\"{lane}=");
    lines
        .iter()
        .flat_map(|line| {
            line.match_indices(open.as_str())
                .map(|(at, _)| &line[at + 1..])
        })
        .filter_map(|rest| {
            rest.split_once('"')
                .map(|(argument, _)| argument.to_owned())
        })
        .collect()
}

/// Returns each way the results step of the job `job` in a workflow's
/// `text` fails to pass a name in [`LANES`] to scripts/compliance-results.sh:
/// it needs an env line `NAME: ${{ needs.<lane>.result }}` and the argument
/// `"<lane>=$NAME"` or `"<lane>=${NAME}"` with the same NAME.
fn lane_wiring_problems(text: &str, job: &str) -> Vec<String> {
    let step = results_step_lines(text, job);
    LANES
        .iter()
        .filter_map(|lane| {
            let Some(name) = result_variable(&step, lane) else {
                return Some(format!(
                    "{lane}: the results step has no env line reading needs.{lane}.result"
                ));
            };
            let accepted = [format!("{lane}=${name}"), format!("{lane}=${{{name}}}")];
            let arguments = lane_arguments(&step, lane);
            (!arguments.iter().any(|argument| accepted.contains(argument)))
                .then(|| format!("{lane}: the results step passes no \"{lane}=${name}\" argument"))
        })
        .collect()
}

/// Returns the text of the workflow `.github/workflows/<name>`.
fn workflow(name: &str) -> String {
    std::fs::read_to_string(root().join(".github/workflows").join(name)).unwrap()
}

#[test]
fn ci_yml_runs_only_on_pull_requests_pushes_and_manual_runs() {
    // compliance-site reads the newest finished run of ci.yml on main, so
    // a scheduled run there, which uploads no report, would hide trew's.
    assert_eq!(
        workflow_events(&workflow("ci.yml")),
        ["pull_request", "push", "workflow_dispatch"]
    );
    assert_eq!(
        workflow_events(&workflow("advisories.yml")),
        ["push", "schedule", "workflow_dispatch"]
    );
}

#[test]
fn the_compliance_job_needs_exactly_the_lanes_the_script_judges() {
    assert_eq!(job_needs(&workflow("ci.yml"), "compliance"), LANES);
}

/// A `compliance` job whose results step wires both lanes correctly, for
/// the twins below to alter one piece at a time.
const WIRED_JOB: &str = r#"  compliance:
    needs: [lane, contract]
    steps:
      # Each job's result reaches the script through env.
      - name: results
        env:
          LANE: ${{ needs.lane.result }}
          CONTRACT: ${{ needs.contract.result }}
        run: |
          sh scripts/compliance-results.sh \
            "lane=$LANE" "contract=$CONTRACT" > "$RUNNER_TEMP/results.json"
      - name: validate
        run: target/debug/trew validate
"#;

/// Returns the problems [`lane_wiring_problems`] finds in [`WIRED_JOB`]
/// after replacing `from` with `to`, which must occur in it.
fn problems_after(from: &str, to: &str) -> Vec<String> {
    assert!(WIRED_JOB.contains(from), "{from}");
    lane_wiring_problems(&WIRED_JOB.replace(from, to), "compliance")
}

#[test]
fn the_compliance_jobs_results_step_passes_every_lane_the_script_judges() {
    // A lane in `needs` but missing from the results step makes the script
    // refuse a missing lane in CI, so the job uploads no report.
    assert_eq!(
        lane_wiring_problems(&workflow("ci.yml"), "compliance"),
        Vec::<String>::new()
    );
    assert_eq!(
        lane_wiring_problems(WIRED_JOB, "compliance"),
        Vec::<String>::new()
    );
}

#[test]
fn the_lane_wiring_check_admits_a_braced_variable() {
    assert_eq!(
        problems_after("\"contract=$CONTRACT\"", "\"contract=${CONTRACT}\""),
        Vec::<String>::new()
    );
}

#[test]
fn the_lane_wiring_check_refuses_a_lane_without_its_env_line() {
    assert_eq!(
        problems_after("          CONTRACT: ${{ needs.contract.result }}\n", ""),
        ["contract: the results step has no env line reading needs.contract.result"]
    );
}

#[test]
fn the_lane_wiring_check_refuses_a_lane_without_its_argument() {
    assert_eq!(
        problems_after(" \"contract=$CONTRACT\"", ""),
        ["contract: the results step passes no \"contract=$CONTRACT\" argument"]
    );
}

#[test]
fn the_lane_wiring_check_refuses_an_env_key_the_argument_does_not_expand() {
    assert_eq!(
        problems_after("CONTRACT: ${{", "CONTRACTS: ${{"),
        ["contract: the results step passes no \"contract=$CONTRACTS\" argument"]
    );
}

#[test]
fn the_lane_wiring_check_refuses_an_argument_that_expands_another_lanes_variable() {
    assert_eq!(
        problems_after("\"contract=$CONTRACT\"", "\"contract=$LANE\""),
        ["contract: the results step passes no \"contract=$CONTRACT\" argument"]
    );
}

#[test]
fn the_lane_wiring_check_refuses_an_env_line_in_another_step() {
    let moved = WIRED_JOB
        .replace("          CONTRACT: ${{ needs.contract.result }}\n", "")
        .replace(
            "        run: target/debug/trew validate\n",
            "        env:\n          CONTRACT: ${{ needs.contract.result }}\n        run: target/debug/trew validate\n",
        );
    assert_eq!(
        lane_wiring_problems(&moved, "compliance"),
        ["contract: the results step has no env line reading needs.contract.result"]
    );
}

#[test]
fn the_lane_wiring_check_ignores_wiring_in_a_comment() {
    let commented = WIRED_JOB
        .replace("          CONTRACT: ${{ needs.contract.result }}\n", "")
        .replace(" \"contract=$CONTRACT\"", "")
        .replace(
            "      # Each job's",
            "      # CONTRACT: ${{ needs.contract.result }} \"contract=$CONTRACT\"\n      # Each job's",
        );
    assert_eq!(
        lane_wiring_problems(&commented, "compliance"),
        ["contract: the results step has no env line reading needs.contract.result"]
    );
}

/// Returns the indentation of `line`, in spaces.
fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// Returns the keys a step's `lines` set, as [`step_lines`] reads them:
/// the names before a `:` on the lines indented as little as any line of
/// the step.
fn step_keys<'a>(lines: &[&'a str]) -> Vec<&'a str> {
    let Some(depth) = lines
        .iter()
        .filter(|line| !line.trim().is_empty())
        .map(|line| indent(line))
        .min()
    else {
        return Vec::new();
    };
    lines
        .iter()
        .filter(|line| !line.trim().is_empty() && indent(line) == depth)
        .filter_map(|line| line.trim().split_once(':').map(|(key, _)| key))
        .collect()
}

/// Returns the shell text of a step's `run` key in its `lines`: the value
/// on the key's own line, or the lines of a `|` block without the block's
/// indentation.
fn run_text(lines: &[&str]) -> String {
    let Some(depth) = lines
        .iter()
        .filter(|line| !line.trim().is_empty())
        .map(|line| indent(line))
        .min()
    else {
        return String::new();
    };
    let Some(at) = lines
        .iter()
        .position(|line| indent(line) == depth && line.trim_start().starts_with("run:"))
    else {
        return String::new();
    };
    let value = lines[at].trim_start()["run:".len()..].trim();
    if value != "|" {
        return value.to_owned();
    }
    let block: Vec<&str> = lines[at + 1..]
        .iter()
        .copied()
        .take_while(|line| line.trim().is_empty() || indent(line) > depth)
        .collect();
    let strip = block
        .iter()
        .filter(|line| !line.trim().is_empty())
        .map(|line| indent(line))
        .min()
        .unwrap_or(0);
    block
        .iter()
        .map(|line| line.get(strip..).unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Returns `line` up to a `#` that starts a word outside quotes, which the
/// shell reads as the start of a comment.
fn uncommented(line: &str) -> &str {
    let mut quote = None;
    let mut previous = ' ';
    for (at, c) in line.char_indices() {
        match quote {
            Some(open) if c == open => quote = None,
            Some(_) => {}
            None if c == '"' || c == '\'' => quote = Some(c),
            None if c == '#' && previous.is_whitespace() => return &line[..at],
            None => {}
        }
        previous = c;
    }
    line
}

/// Returns the commands of a step's shell text `run`, each as its words:
/// each line cut at its comment, and a line that ends with a backslash
/// joined to the next.
///
/// This reads the text with a few shell rules, not a shell parser, so
/// wiring the shell would not run can still pass. It misses commands joined
/// on one line by `;`, `&&`, `||` or a pipe, a subshell or a function, a
/// quoted word holding a space, which it splits, a here-document, a
/// variable that holds part of a command, and YAML's folded (`>`) and
/// quoted scalars. A redirect written without a space, such as `>file`,
/// reads as one word, so the check refuses it rather than missing it.
fn commands(run: &str) -> Vec<Vec<String>> {
    let mut commands = Vec::new();
    let mut current = String::new();
    for line in run.lines() {
        let line = uncommented(line);
        if let Some(head) = line.trim_end().strip_suffix('\\') {
            current.push_str(head);
            current.push(' ');
            continue;
        }
        current.push_str(line);
        let words: Vec<String> = current.split_whitespace().map(str::to_owned).collect();
        if !words.is_empty() {
            commands.push(words);
        }
        current.clear();
    }
    let words: Vec<String> = current.split_whitespace().map(str::to_owned).collect();
    if !words.is_empty() {
        commands.push(words);
    }
    commands
}

/// Returns the commands of the step named `name` in the job `job` of a
/// workflow's `text`, as [`commands`] reads its `run` key.
fn step_commands(text: &str, job: &str, name: &str) -> Vec<Vec<String>> {
    commands(&run_text(&step_lines(text, job, name)))
}

/// Returns the rules that a step's `commands` pass to
/// scripts/language-version.sh: the words after the script's path up to a
/// `>`, or `None` when no command runs the script.
fn language_rules(commands: &[Vec<String>]) -> Option<Vec<String>> {
    let words = commands.iter().find(|words| {
        words
            .iter()
            .any(|word| word == "scripts/language-version.sh")
    })?;
    Some(
        words
            .iter()
            .skip_while(|word| *word != "scripts/language-version.sh")
            .skip(1)
            .take_while(|word| *word != ">")
            .cloned()
            .collect(),
    )
}

/// Returns the word after the first `>` in a step's `commands`, the file
/// the step writes its results to.
fn redirect_target(commands: &[Vec<String>]) -> Option<String> {
    commands
        .iter()
        .find_map(|words| words.iter().skip_while(|word| *word != ">").nth(1))
        .cloned()
}

/// Returns each word after a `--results` in the `trew report` commands of
/// a step's `commands`.
fn results_arguments(commands: &[Vec<String>]) -> Vec<String> {
    commands
        .iter()
        .filter(|words| {
            words.first().is_some_and(|word| word.ends_with("trew"))
                && words.get(1).is_some_and(|word| word == "report")
        })
        .flat_map(|words| {
            words
                .windows(2)
                .filter(|pair| pair[0] == "--results")
                .map(|pair| pair[1].clone())
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Returns where the step named `name` starts among the lines of the job
/// `job` in a workflow's `text`, or `None` when the job has no such step.
fn step_start(text: &str, job: &str, name: &str) -> Option<usize> {
    let key = format!("- name: {name}");
    job_lines(text, job)
        .into_iter()
        .position(|line| line.trim() == key)
}

/// The steps of the `compliance` job that [`report_wiring_problems`]
/// reads.
const REPORT_STEPS: [&str; 3] = ["results", "language version", "report"];

/// Returns each way the job `job` in a workflow's `text` fails to report
/// trew's language-version rules: its `language version` step must run
/// scripts/language-version.sh with exactly [`LANGUAGE_RULES`]; the
/// `results` and `language version` steps must start before the `report`
/// step and write different files; the `report` step's `trew report` must
/// pass `--results` with each of those files; and none of the three steps
/// may set `if` or `working-directory`. A `working-directory` under the
/// job's or the workflow's `defaults` is not read.
fn report_wiring_problems(text: &str, job: &str) -> Vec<String> {
    let mut problems = Vec::new();
    match language_rules(&step_commands(text, job, "language version")) {
        None => problems.push(
            "the job has no language version step that runs scripts/language-version.sh".to_owned(),
        ),
        Some(rules) if rules != LANGUAGE_RULES => problems.push(format!(
            "the language version step judges {rules:?}, not {LANGUAGE_RULES:?}"
        )),
        Some(_) => {}
    }
    for step in REPORT_STEPS {
        let keys = step_keys(&step_lines(text, job, step));
        if keys.contains(&"if") {
            problems.push(format!("the {step} step sets if, so it may be skipped"));
        }
        if keys.contains(&"working-directory") {
            problems.push(format!(
                "the {step} step sets working-directory, so it runs outside the root"
            ));
        }
    }
    let report = step_start(text, job, "report");
    for step in ["results", "language version"] {
        if let (Some(start), Some(report)) = (step_start(text, job, step), report)
            && start > report
        {
            problems.push(format!("the {step} step runs after the report step"));
        }
    }
    let targets = ["results", "language version"]
        .map(|step| (step, redirect_target(&step_commands(text, job, step))));
    if let [(_, Some(results)), (_, Some(language))] = &targets
        && results == language
    {
        problems.push(format!(
            "the results step and the language version step both write {results}"
        ));
    }
    let passed = results_arguments(&step_commands(text, job, "report"));
    for (step, target) in targets {
        match target {
            None => problems.push(format!("the {step} step writes no results file")),
            Some(file) if !passed.contains(&file) => problems.push(format!(
                "the report step passes no --results {file} from the {step} step"
            )),
            Some(_) => {}
        }
    }
    problems
}

/// A `compliance` job whose steps report both results files, for the
/// twins below to alter one piece at a time.
const REPORTED_JOB: &str = r#"  compliance:
    needs: [lane, contract]
    steps:
      - name: results
        env:
          LANE: ${{ needs.lane.result }}
          CONTRACT: ${{ needs.contract.result }}
        run: |
          sh scripts/compliance-results.sh \
            "lane=$LANE" "contract=$CONTRACT" > "$RUNNER_TEMP/results.json"
      - name: language version
        run: sh scripts/language-version.sh rust-standards/BASE-58 > "$RUNNER_TEMP/language-version.json"
      - name: report
        run: |
          target/debug/trew report --results "$RUNNER_TEMP/results.json" \
            --results "$RUNNER_TEMP/language-version.json" --out compliance.json
"#;

/// Returns the problems [`report_wiring_problems`] finds in
/// [`REPORTED_JOB`] after replacing `from` with `to`, which must occur in
/// it.
fn report_problems_after(from: &str, to: &str) -> Vec<String> {
    assert!(REPORTED_JOB.contains(from), "{from}");
    report_wiring_problems(&REPORTED_JOB.replace(from, to), "compliance")
}

#[test]
fn the_compliance_job_judges_the_bound_language_rules_and_reports_both_results_files() {
    // A rule bound in rust-standards.toml but not judged reads stale on the
    // page, and a results file not passed to `trew report` reaches no row.
    assert_eq!(
        report_wiring_problems(&workflow("ci.yml"), "compliance"),
        Vec::<String>::new()
    );
    assert_eq!(
        report_wiring_problems(REPORTED_JOB, "compliance"),
        Vec::<String>::new()
    );
}

#[test]
fn the_report_wiring_check_refuses_a_report_step_without_the_language_results() {
    assert_eq!(
        report_problems_after(
            " \\\n            --results \"$RUNNER_TEMP/language-version.json\"",
            ""
        ),
        [
            "the report step passes no --results \"$RUNNER_TEMP/language-version.json\" from the language version step"
        ]
    );
}

#[test]
fn the_report_wiring_check_refuses_a_report_step_without_the_lane_results() {
    assert_eq!(
        report_problems_after(
            "report --results \"$RUNNER_TEMP/results.json\" \\\n            ",
            "report "
        ),
        ["the report step passes no --results \"$RUNNER_TEMP/results.json\" from the results step"]
    );
}

#[test]
fn the_report_wiring_check_refuses_a_language_rule_the_map_does_not_bind() {
    assert_eq!(
        report_problems_after(
            "rust-standards/BASE-58 >",
            "rust-standards/BASE-58 language-version/rust-version >"
        ),
        [
            "the language version step judges [\"rust-standards/BASE-58\", \"language-version/rust-version\"], not [\"rust-standards/BASE-58\"]"
        ]
    );
}

#[test]
fn the_report_wiring_check_refuses_a_job_without_a_language_version_step() {
    assert_eq!(
        report_problems_after("- name: language version", "- name: language"),
        [
            "the job has no language version step that runs scripts/language-version.sh",
            "the language version step writes no results file",
        ]
    );
}

/// The language version step of [`REPORTED_JOB`].
const LANGUAGE_STEP: &str = "      - name: language version\n        run: sh scripts/language-version.sh rust-standards/BASE-58 > \"$RUNNER_TEMP/language-version.json\"\n";

/// Returns the problems [`report_wiring_problems`] finds in
/// [`REPORTED_JOB`] after each replacement of `from` with `to` in turn,
/// each `from` occurring in the text it replaces.
fn report_problems_after_all(replacements: &[(&str, &str)]) -> Vec<String> {
    let job = replacements
        .iter()
        .fold(REPORTED_JOB.to_owned(), |job, (from, to)| {
            assert!(job.contains(from), "{from}");
            job.replace(from, to)
        });
    report_wiring_problems(&job, "compliance")
}

#[test]
fn the_report_wiring_check_refuses_a_language_version_step_after_the_report_step() {
    // `trew report` would read a file that does not exist yet, so the job
    // fails on main and uploads no report.
    let moved = REPORTED_JOB.replace(LANGUAGE_STEP, "") + LANGUAGE_STEP;
    assert_eq!(
        report_wiring_problems(&moved, "compliance"),
        ["the language version step runs after the report step"]
    );
}

#[test]
fn the_report_wiring_check_admits_a_language_version_step_before_the_results_step() {
    let moved = REPORTED_JOB.replace(LANGUAGE_STEP, "").replace(
        "      - name: results\n",
        &format!("{LANGUAGE_STEP}      - name: results\n"),
    );
    assert_ne!(moved, REPORTED_JOB);
    assert_eq!(
        report_wiring_problems(&moved, "compliance"),
        Vec::<String>::new()
    );
}

#[test]
fn the_report_wiring_check_refuses_a_language_version_step_that_overwrites_the_lane_results() {
    // The script's output would replace the lanes' results, and the report
    // would show the lane rules with no result under a green job.
    assert_eq!(
        report_problems_after_all(&[
            (
                "BASE-58 > \"$RUNNER_TEMP/language-version.json\"",
                "BASE-58 > \"$RUNNER_TEMP/results.json\""
            ),
            (
                " \\\n            --results \"$RUNNER_TEMP/language-version.json\"",
                ""
            ),
        ]),
        ["the results step and the language version step both write \"$RUNNER_TEMP/results.json\""]
    );
}

#[test]
fn the_report_wiring_check_refuses_a_results_step_that_writes_the_language_results_file() {
    assert_eq!(
        report_problems_after_all(&[
            (
                "\"contract=$CONTRACT\" > \"$RUNNER_TEMP/results.json\"",
                "\"contract=$CONTRACT\" > \"$RUNNER_TEMP/language-version.json\""
            ),
            (
                "report --results \"$RUNNER_TEMP/results.json\" \\",
                "report \\"
            ),
        ]),
        [
            "the results step and the language version step both write \"$RUNNER_TEMP/language-version.json\""
        ]
    );
}

#[test]
fn the_report_wiring_check_admits_a_language_results_file_of_any_other_name() {
    assert_eq!(
        report_problems_after_all(&[(
            "\"$RUNNER_TEMP/language-version.json\"",
            "\"$RUNNER_TEMP/language.json\""
        )]),
        Vec::<String>::new()
    );
}

/// The report step's continued `--results` for the language version
/// step's file and the `--out` after it, as [`REPORTED_JOB`] writes them.
const LANGUAGE_ARGUMENT: &str =
    " \\\n            --results \"$RUNNER_TEMP/language-version.json\" --out compliance.json";

/// The problem the report wiring check names when the report step does not
/// pass the language version step's file.
const NO_LANGUAGE_RESULTS: &str = "the report step passes no --results \"$RUNNER_TEMP/language-version.json\" from the language version step";

#[test]
fn the_report_wiring_check_refuses_language_results_only_in_a_comment() {
    assert_eq!(
        report_problems_after(
            LANGUAGE_ARGUMENT,
            " --out compliance.json # --results \"$RUNNER_TEMP/language-version.json\""
        ),
        [NO_LANGUAGE_RESULTS]
    );
}

#[test]
fn the_report_wiring_check_admits_a_trailing_comment_after_the_arguments() {
    assert_eq!(
        report_problems_after(
            "--out compliance.json\n",
            "--out compliance.json # the page reads this file\n"
        ),
        Vec::<String>::new()
    );
}

#[test]
fn the_report_wiring_check_refuses_a_report_command_whose_continuation_is_dropped() {
    // The second line would run as its own command, which fails with 127.
    assert_eq!(
        report_problems_after(
            "\"$RUNNER_TEMP/results.json\" \\\n",
            "\"$RUNNER_TEMP/results.json\"\n"
        ),
        [NO_LANGUAGE_RESULTS]
    );
}

#[test]
fn the_report_wiring_check_admits_a_report_command_on_one_line() {
    assert_eq!(
        report_problems_after(
            "\"$RUNNER_TEMP/results.json\" \\\n            --results",
            "\"$RUNNER_TEMP/results.json\" --results"
        ),
        Vec::<String>::new()
    );
}

#[test]
fn the_report_wiring_check_refuses_language_results_passed_to_another_command() {
    assert_eq!(
        report_problems_after(
            LANGUAGE_ARGUMENT,
            " --out compliance.json\n          echo --results \"$RUNNER_TEMP/language-version.json\""
        ),
        [NO_LANGUAGE_RESULTS]
    );
}

#[test]
fn the_report_wiring_check_admits_another_command_beside_the_report_command() {
    assert_eq!(
        report_problems_after(
            "          target/debug/trew report",
            "          echo --results \"$RUNNER_TEMP/other.json\"\n          target/debug/trew report"
        ),
        Vec::<String>::new()
    );
}

#[test]
fn the_report_wiring_check_refuses_a_condition_on_the_language_version_step() {
    assert_eq!(
        report_problems_after(
            "      - name: language version\n",
            "      - name: language version\n        if: false\n"
        ),
        ["the language version step sets if, so it may be skipped"]
    );
}

#[test]
fn the_report_wiring_check_refuses_a_working_directory_on_the_language_version_step() {
    // The script reads rust-toolchain.toml from the directory it runs in.
    assert_eq!(
        report_problems_after(
            "      - name: language version\n",
            "      - name: language version\n        working-directory: crates\n"
        ),
        ["the language version step sets working-directory, so it runs outside the root"]
    );
}

#[test]
fn the_report_wiring_check_admits_other_keys_on_the_language_version_step() {
    assert_eq!(
        report_problems_after(
            "      - name: language version\n",
            "      - name: language version\n        timeout-minutes: 5\n"
        ),
        Vec::<String>::new()
    );
}

#[test]
fn trews_own_checkout_passes_its_language_rules_and_the_report_reads_them_current() {
    let output = Command::new("/bin/sh")
        .arg(root().join("scripts/language-version.sh"))
        .args(LANGUAGE_RULES)
        .current_dir(root())
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .output()
        .unwrap();
    assert_exit(&output, 0);
    let language: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(schema_problems(&language).is_empty());
    let results: Vec<&str> = language["rules"]
        .as_array()
        .unwrap()
        .iter()
        .map(|rule| rule["result"].as_str().unwrap())
        .collect();
    assert_eq!(results, ["pass"; LANGUAGE_RULES.len()]);

    let dir = tempfile::tempdir().unwrap();
    let lanes = dir.path().join("results.json");
    std::fs::write(
        &lanes,
        document_of(&["lane=success", "contract=success"]).to_string(),
    )
    .unwrap();
    let language_file = dir.path().join("language-version.json");
    std::fs::write(&language_file, language.to_string()).unwrap();
    let output = trew(
        &root(),
        &[
            "report",
            "--results",
            lanes.to_str().unwrap(),
            "--results",
            language_file.to_str().unwrap(),
            "--json",
        ],
    );
    assert_exit(&output, 0);
    let states = states(&json_of(&output));
    for rule in LANGUAGE_RULES {
        assert!(
            states.contains(&(rule.to_owned(), "current".to_owned())),
            "{states:?}"
        );
    }
}
