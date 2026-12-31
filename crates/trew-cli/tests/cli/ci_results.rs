//! trew's own results from CI: the `[[job]]` entries of trew's
//! standards.toml, which `trew results from-jobs` reads to turn each lane
//! job's result into trew's own results file, and the jobs of ci.yml that
//! call trew's compliance.yml with GitHub's `needs`. The report the built
//! `trew` writes from those results judges the version pin of trew's own
//! index.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use serde_json::{Value, json};

use crate::support::{
    assert_exit, assert_valid_report, command, header_needs_job, json_file, json_of, trew,
};

/// The lanes, which trew's first two `[[job]]` entries, the cases of its
/// suite `gates` and the `needs` of ci.yml's jobs that call compliance.yml
/// all name. [`JOBS`] adds `file-size` to them.
const LANES: [&str; 2] = ["lane", "contract"];

/// The jobs that trew's `[[job]]` entries name, in their order, which are
/// also the `needs` of each ci.yml job that calls compliance.yml: the lanes
/// and `file-size`, which judges REPO-12 alone.
const JOBS: [&str; 3] = ["lane", "contract", "file-size"];

/// The rules of crumbkit's standard that the `lane` job's Clippy and tests
/// check, which its `[[job]]` judges with that job's result, after `local/lane`.
const LANE_CRUMBKIT_RULES: [&str; 11] = [
    "crumbkit/KIT-2",
    "crumbkit/KIT-4",
    "crumbkit/KIT-5",
    "crumbkit/KIT-6",
    "crumbkit/KIT-7",
    "crumbkit/KIT-8",
    "crumbkit/KIT-9",
    "crumbkit/KIT-DUR-1",
    "crumbkit/KIT-DUR-2",
    "crumbkit/KIT-PROC-1",
    "crumbkit/KIT-USE-2",
];

/// The rules that the `file-size` job, a ci.yml job outside the lanes,
/// judges through its `[[job]]`: REPO-12. It runs on each pull request and
/// in each run on main, and is no case of the suite `gates`.
const FILE_SIZE_RULES: [&str; 1] = ["repo-standards/REPO-12"];

/// The ci.yml jobs that call trew's compliance.yml with `needs`.
const CALLERS: [&str; 3] = ["standards", "compliance", "needs-report"];

/// Returns the full name of each case of the suites that trew's own
/// standards.toml declares.
fn declared_cases() -> Vec<String> {
    trew::read(&root())
        .unwrap()
        .suites
        .iter()
        .flat_map(|suite| {
            suite
                .cases
                .iter()
                .map(|case| format!("{}/{case}", suite.name))
        })
        .collect()
}

/// Returns GitHub's `needs` with the result `lane` for the `lane` job,
/// `contract` for the `contract` job and `file_size` for the `file-size`
/// job.
fn needs(lane: &str, contract: &str, file_size: &str) -> Value {
    json!({
        "lane": {"result": lane, "outputs": {}},
        "contract": {"result": contract, "outputs": {}},
        "file-size": {"result": file_size, "outputs": {}}
    })
}

/// Returns the results file that `trew results from-jobs` prints for
/// trew's own checkout from `needs(lane, contract, "success")`, after
/// checking that it exited with 0.
fn document_of(lane: &str, contract: &str) -> Value {
    document_from(&needs(lane, contract, "success"))
}

/// Returns the results file that `trew results from-jobs` prints for
/// trew's own checkout from `needs`, after checking that it exited with 0.
fn document_from(needs: &Value) -> Value {
    let mut child = command(&root(), &["results", "from-jobs", "--needs", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(needs.to_string().as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert_exit(&output, 0);
    serde_json::from_slice(&output.stdout)
        .unwrap_or_else(|error| panic!("{error}: {}", String::from_utf8_lossy(&output.stdout)))
}

/// Runs `trew report --json` on trew's own checkout with `document` as its
/// results file and returns what it printed.
fn report_json(document: &Value) -> Value {
    let dir = tempfile::tempdir().unwrap();
    let results = dir.path().join("results.json");
    std::fs::write(&results, document.to_string()).unwrap();
    let output = trew(
        &root(),
        &["report", "--results", results.to_str().unwrap(), "--json"],
    );
    assert_exit(&output, 0);
    json_of(&output)
}

/// Returns the one suite of the report that trew writes for its own
/// checkout from the results of `needs(lane, contract, "success")`.
fn own_suite(lane: &str, contract: &str) -> Value {
    let dir = tempfile::tempdir().unwrap();
    let results = dir.path().join("results.json");
    let out = dir.path().join("report.json");
    std::fs::write(&results, document_of(lane, contract).to_string()).unwrap();
    let output = trew(
        &root(),
        &[
            "report",
            "--results",
            results.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
        ],
    );
    assert_exit(&output, 0);
    let report = json_file(&out);
    assert_valid_report(&report);
    assert_eq!(report["suites"].as_array().unwrap().len(), 1);
    report["suites"][0].clone()
}

/// Returns the full name of each rule of trew's own standards.toml that
/// `trew report` judges itself: a version pin, a word limit, a Dependabot
/// check or a secrets check.
fn self_judged_rules() -> Vec<String> {
    trew::read(&root())
        .unwrap()
        .rules
        .iter()
        .filter(|rule| {
            !rule.pins.is_empty()
                || rule.limit.is_some()
                || rule.dependabot.is_some()
                || rule.secrets.is_some()
        })
        .map(trew::Rule::name)
        .collect()
}

/// The full names of trew's rules that a `[[review]]` judges, such as the
/// rules of crumbkit's standard that no lane checks.
fn reviewed_rules() -> Vec<String> {
    trew::read(&root())
        .unwrap()
        .rules
        .iter()
        .filter(|rule| !rule.reviews.is_empty())
        .map(trew::Rule::name)
        .collect()
}

/// The repository's root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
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

/// Returns the states of the rows of `report` for the crumbkit rules that
/// the `lane` job checks, by rule.
fn lane_crumbkit_states(report: &Value) -> Vec<(String, String)> {
    states(report)
        .into_iter()
        .filter(|(rule, _)| LANE_CRUMBKIT_RULES.contains(&rule.as_str()))
        .collect()
}

/// Returns `(rule, state)` for each crumbkit rule the `lane` job checks,
/// in the order [`states`] sorts them.
fn each_lane_crumbkit_rule(state: &str) -> Vec<(String, String)> {
    let mut rows: Vec<(String, String)> = LANE_CRUMBKIT_RULES
        .iter()
        .map(|rule| ((*rule).to_owned(), state.to_owned()))
        .collect();
    rows.sort();
    rows
}

/// Returns the entries of `document` for the crumbkit rules.
fn crumbkit_entries(document: &Value) -> Vec<Value> {
    document["rules"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|entry| entry["id"].as_str().unwrap().starts_with("crumbkit/"))
        .cloned()
        .collect()
}

#[test]
fn trews_jobs_write_results_that_the_schema_and_trew_report_accept_for_every_result() {
    let document = document_of("success", "failure");
    let problems = schema_problems(&document);
    assert!(problems.is_empty(), "{problems:#?}");
    let skipped = document_of("skipped", "cancelled");
    let problems = schema_problems(&skipped);
    assert!(problems.is_empty(), "{problems:#?}");
    assert_eq!(skipped["rules"][0]["id"], "local/lane");
    assert_eq!(skipped["rules"][0]["code"], "trew::lanes::skipped");
    for entry in crumbkit_entries(&skipped) {
        assert_eq!(entry["result"], "not_run", "{entry}");
        assert_eq!(entry["code"], "trew::lanes::skipped", "{entry}");
    }

    let report = report_json(&document);
    assert_eq!(
        lane_states(&report),
        [
            ("local/contract".to_owned(), "failing".to_owned()),
            ("local/lane".to_owned(), "current".to_owned()),
        ]
    );
    assert_eq!(
        lane_crumbkit_states(&report),
        each_lane_crumbkit_rule("current")
    );

    let report = report_json(&skipped);
    assert_eq!(
        lane_states(&report),
        [
            ("local/contract".to_owned(), "not_readable".to_owned()),
            ("local/lane".to_owned(), "not_readable".to_owned()),
        ]
    );
    assert_eq!(
        lane_crumbkit_states(&report),
        each_lane_crumbkit_rule("not_readable")
    );
}

#[test]
fn a_failing_lane_job_fails_the_crumbkit_rules_it_checks_and_a_passing_one_passes_them() {
    let failed = document_of("failure", "success");
    let entries = crumbkit_entries(&failed);
    assert_eq!(entries.len(), LANE_CRUMBKIT_RULES.len(), "{failed}");
    for entry in &entries {
        assert_eq!(entry["result"], "fail", "{entry}");
    }
    assert_eq!(
        lane_crumbkit_states(&report_json(&failed)),
        each_lane_crumbkit_rule("failing")
    );

    for entry in crumbkit_entries(&document_of("success", "failure")) {
        assert_eq!(entry["result"], "pass", "{entry}");
    }
}

#[test]
fn trews_jobs_judge_each_lane_rule_its_crumbkit_rules_each_gates_case_and_repo_12_in_order() {
    let ids: Vec<String> = document_of("success", "success")["rules"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["id"].as_str().unwrap().to_owned())
        .collect();
    let expected: Vec<String> = std::iter::once("local/lane".to_owned())
        .chain(LANE_CRUMBKIT_RULES.iter().map(|rule| (*rule).to_owned()))
        .chain(["gates/lane", "local/contract", "gates/contract"].map(str::to_owned))
        .chain(FILE_SIZE_RULES.map(str::to_owned))
        .collect();
    assert_eq!(ids, expected);
}

#[test]
fn the_file_size_job_gives_repo_12_its_result() {
    for (result, expected) in [("success", "pass"), ("failure", "fail")] {
        let document = document_from(&needs("success", "success", result));
        let entry = document["rules"]
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry["id"] == "repo-standards/REPO-12")
            .unwrap_or_else(|| panic!("no REPO-12 entry: {document}"))
            .clone();
        assert_eq!(entry["result"], expected, "{result}: {entry}");
    }
}

#[test]
fn trews_standards_toml_declares_the_rules_its_jobs_judge_and_otherwise_only_self_judged_or_reviewed_rules()
 {
    let output = trew(&root(), &["list", "--json"]);
    assert_exit(&output, 0);
    let mut declared: Vec<String> = json_of(&output)["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["rule"].as_str().unwrap().to_owned())
        .collect();
    declared.sort();
    let mut judged_rules: Vec<String> = LANES
        .iter()
        .map(|lane| format!("local/{lane}"))
        .chain(LANE_CRUMBKIT_RULES.iter().map(|rule| (*rule).to_owned()))
        .chain(FILE_SIZE_RULES.map(str::to_owned))
        .collect();
    judged_rules.sort();
    let cases = declared_cases();
    let reviewed = reviewed_rules();
    let local: Vec<&String> = reviewed
        .iter()
        .filter(|rule| rule.starts_with("local/"))
        .collect();
    assert!(
        local.is_empty(),
        "a lane's rule takes its job's result, not a review: {local:?}"
    );
    let mut expected: Vec<String> = judged_rules
        .iter()
        .cloned()
        .chain(self_judged_rules())
        .chain(reviewed)
        .collect();
    expected.sort();
    assert_eq!(declared, expected);
    let mut judged: Vec<String> = trew::read(&root())
        .unwrap()
        .jobs
        .iter()
        .flat_map(|job| job.judges.clone())
        .filter(|id| !cases.contains(id))
        .collect();
    judged.sort();
    assert_eq!(judged, judged_rules);
}

#[test]
fn trews_jobs_are_the_lanes_and_file_size_and_its_gates_suite_holds_the_lanes() {
    let names: Vec<String> = trew::read(&root())
        .unwrap()
        .jobs
        .iter()
        .map(|job| job.name.clone())
        .collect();
    assert_eq!(names, JOBS);
    assert_eq!(declared_cases(), LANES.map(|lane| format!("gates/{lane}")));
}

#[test]
fn trews_own_report_holds_the_gates_suite_with_each_jobs_result() {
    let passed = own_suite("success", "success");
    assert_eq!(passed["id"], "/suites/trew-gates");
    assert_eq!(passed["groups"], json!(["/rules/groups/testing"]));
    assert_eq!(passed["run"]["outcome"], "pass");

    let failed = own_suite("success", "failure");
    assert_eq!(failed["run"]["outcome"], "fail");
    assert_eq!(
        failed["run"]["failed"],
        json!([{"case": "contract", "note": null}])
    );

    let skipped = own_suite("success", "skipped");
    assert_eq!(skipped["run"], Value::Null);
    assert_eq!(skipped["code"], "trew::lanes::skipped");
}

#[test]
fn trews_own_indexes_name_one_standards_commit() {
    let standards = trew::read(&root()).unwrap();
    assert!(standards.set_commit.is_some(), "{:?}", standards.warnings);
}

#[test]
fn trews_own_checkout_passes_the_rules_it_judges_itself_and_the_report_reads_them_current() {
    let self_judged = self_judged_rules();
    assert!(
        !self_judged.is_empty(),
        "trew's own indexes give trew no rule to judge itself"
    );
    let states = states(&report_json(&document_of("success", "success")));
    for rule in self_judged {
        assert!(
            states.contains(&(rule.clone(), "current".to_owned())),
            "{rule}: {states:?}"
        );
    }
}

/// Returns the events of the `on:` block of a workflow's `text`.
///
/// This reads the workflow as lines: it handles a block `on:` whose events
/// are keys indented by two spaces, as ci.yml writes them, and misses the
/// inline forms `on: push` and `on: [push]`.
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

/// Returns the lines of the step named `name` in the job `job` of a
/// workflow's `text`, leaving out comment lines: the lines after its
/// `- name: <name>` up to the next line indented no deeper than that one.
/// Like [`workflow_events`], this reads lines, not YAML, and misses a step
/// whose `name` is not its first key.
pub(crate) fn step_lines<'a>(text: &'a str, job: &str, name: &str) -> Vec<&'a str> {
    let lines: Vec<&str> = job_lines(text, job)
        .into_iter()
        .filter(|line| !line.trim_start().starts_with('#'))
        .collect();
    let key = format!("- name: {name}");
    let Some(start) = lines.iter().position(|line| line.trim() == key) else {
        return Vec::new();
    };
    let step_indent = indent(lines[start]);
    lines[start + 1..]
        .iter()
        .copied()
        .take_while(|line| line.trim().is_empty() || indent(line) > step_indent)
        .collect()
}

/// Returns the indentation of `line`, in spaces.
fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// Returns the shell text of a step's `run` key in its `lines`: the value
/// on the key's own line, or the lines of a `|` block without the block's
/// indentation.
pub(crate) fn run_text(lines: &[&str]) -> String {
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

/// Returns the text of the workflow `.github/workflows/<name>`.
pub(crate) fn workflow(name: &str) -> String {
    std::fs::read_to_string(root().join(".github/workflows").join(name)).unwrap()
}

/// Returns the job `job` of ci.yml, parsed.
fn ci_job(job: &str) -> Value {
    let ci: Value = serde_saphyr::from_str(&workflow("ci.yml")).unwrap();
    let found = ci["jobs"][job].clone();
    assert!(found.is_object(), "ci.yml has no job {job}");
    found
}

/// The start of the `uses` of a job that calls trew's compliance.yml.
const COMPLIANCE_YML: &str = "crumbkit/trew/.github/workflows/compliance.yml@";

/// Returns the commit at which the `compliance` job of ci.yml calls
/// compliance.yml, after checking that it is a full commit id.
fn pinned_commit() -> String {
    let uses = ci_job("compliance")["uses"].as_str().unwrap().to_owned();
    let commit = uses
        .strip_prefix(COMPLIANCE_YML)
        .unwrap_or_else(|| panic!("the compliance job calls {uses}"));
    assert!(
        commit.len() == 40 && commit.chars().all(|c| c.is_ascii_hexdigit()),
        "the compliance job calls compliance.yml at {commit}, not a commit id"
    );
    commit.to_owned()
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

/// The header shows a caller whose `needs` are its lanes; trew's
/// `compliance` job also needs `file-size`, whose `[[job]]` judges REPO-12.
#[test]
fn the_compliance_job_is_the_caller_job_of_compliance_yml_s_header_with_file_size_in_its_needs() {
    let header = header_needs_job().replace("<commit>", &pinned_commit());
    let header: Value = serde_saphyr::from_str(&header).unwrap();
    let mut caller = header["compliance"].clone();
    assert_eq!(caller["needs"], json!(LANES));
    caller["needs"] = json!(JOBS);
    assert_eq!(ci_job("compliance"), caller);
}

#[test]
fn each_job_that_calls_compliance_yml_needs_the_jobs_and_passes_their_needs_at_one_commit() {
    let uses = format!("{COMPLIANCE_YML}{}", pinned_commit());
    for job in CALLERS {
        let found = ci_job(job);
        assert_eq!(found["needs"], json!(JOBS), "{job}");
        assert_eq!(found["uses"], uses.as_str(), "{job}");
        assert_eq!(found["permissions"], json!({"contents": "read"}), "{job}");
        assert_eq!(found["with"]["needs"], "${{ toJSON(needs) }}", "{job}");
        assert!(
            found["if"].as_str().unwrap().starts_with("!cancelled() "),
            "the {job} job runs whatever the jobs' results: {found}"
        );
    }
}

#[test]
fn the_standards_job_gates_each_pull_request_with_the_jobs_needs() {
    // trew's standards.toml adopts REPO-1, which the gate fails on an
    // AGENTS.md over its limit, and the `[[job]]` entries, which the gate
    // fails on a failing lane or `file-size` job.
    assert!(
        self_judged_rules().contains(&"repo-standards/REPO-1".to_owned()),
        "standards.toml adopts REPO-1 through repo-standards.toml"
    );
    let standards = ci_job("standards");
    assert_eq!(
        standards["if"],
        "!cancelled() && github.event_name == 'pull_request'"
    );
    assert_eq!(
        standards["with"],
        json!({"needs": "${{ toJSON(needs) }}", "gate": true})
    );
}

#[test]
fn the_needs_report_job_writes_the_report_on_each_pull_request_and_its_check_reads_it() {
    let report = ci_job("needs-report");
    assert_eq!(
        report["if"],
        "!cancelled() && github.event_name == 'pull_request'"
    );
    assert_eq!(report["with"], json!({"needs": "${{ toJSON(needs) }}"}));

    let check = ci_job("needs-report-check");
    assert_eq!(
        check["needs"],
        json!(["lane", "contract", "file-size", "needs-report"])
    );
    assert_eq!(
        check["if"],
        "!cancelled() && github.event_name == 'pull_request'"
    );
    let steps = check["steps"].as_array().unwrap();
    let download = steps
        .iter()
        .find(|step| {
            step["uses"]
                .as_str()
                .is_some_and(|uses| uses.starts_with("actions/download-artifact@"))
        })
        .expect("the check downloads the uploaded report");
    assert_eq!(download["with"]["name"], "compliance");
    let run = steps
        .iter()
        .find(|step| step["name"] == "check the uploaded report")
        .expect("the check has a step that runs the test");
    assert_eq!(run["env"]["TREW_UPLOADED_NEEDS"], "${{ toJSON(needs) }}");
    let script = run["run"].as_str().unwrap();
    assert!(
        script.contains("TREW_UPLOADED_REPORT=\"$RUNNER_TEMP/uploaded/compliance.json\""),
        "{script}"
    );
    assert!(
        script.contains("--test uploaded_report --ignore-default-filter"),
        "{script}"
    );
    assert!(
        !script.contains("${{"),
        "no expression is interpolated into the check's shell command: {script}"
    );
}

#[test]
fn trew_has_no_copied_compliance_results_script() {
    assert!(
        !root().join("scripts/compliance-results.sh").exists(),
        "trew results from-jobs replaces the script"
    );
}

/// REPO-12: the `file-size` job runs crumbkit/standards' file-size.yml on
/// each pull request and in each run on main, and its condition also admits
/// merge-queue runs, as file-size.yml's header shows its callers. That
/// workflow downloads bin/file-size from the commit that
/// standards/repo-standards.toml names, so the job pins file-size.yml at
/// the same commit, and the index lists REPO-12.
#[test]
fn the_file_size_job_runs_on_pull_requests_and_on_main_at_the_index_commit() {
    let index = std::fs::read_to_string(root().join("standards/repo-standards.toml")).unwrap();
    let commit = index
        .lines()
        .find_map(|line| line.strip_prefix("commit = \""))
        .and_then(|rest| rest.strip_suffix('"'))
        .expect("the index names a commit");
    assert!(
        index.contains("\n\"REPO-12\" = "),
        "the index lists REPO-12"
    );
    let job = ci_job("file-size");
    assert_eq!(
        job["if"],
        "github.event_name == 'pull_request' || github.event_name == 'merge_group' \
         || github.ref == 'refs/heads/main'"
    );
    assert_eq!(job["permissions"], json!({"contents": "read"}));
    assert_eq!(
        job["uses"],
        format!("crumbkit/standards/.github/workflows/file-size.yml@{commit}").as_str()
    );
}
