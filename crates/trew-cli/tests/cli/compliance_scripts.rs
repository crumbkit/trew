//! The golden test of `trew results from-jobs` against the nine
//! compliance-results.sh scripts that it replaces. Each script is copied
//! into tests/fixtures/compliance-results/<repository>, beside a
//! standards.toml whose `[[job]]` entries hold the script's table, and
//! README.md there names the commit each came from. For every combination
//! of its jobs' results, the script's document and the document that
//! `from-jobs` prints for the same `needs` hold the same entries.
//!
//! Two differences are known, and the test names each:
//!
//! - Seven scripts spell the code of a `not_run` entry with their own
//!   name, such as `deadband::lanes::cancelled`, or as
//!   `crumbkit::gates::cancelled`. `from-jobs` always writes
//!   `trew::lanes::<result>`, so the test reads each script's code with
//!   that spelling.
//! - crumbkit's script also fails three rules whatever the jobs did, which
//!   no job judges. The test checks that those are the only entries
//!   `from-jobs` leaves out.
//!
//! The fixtures go when the last repository deletes its script.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};

/// The results a script accepts. `from-jobs` also accepts `abandoned`,
/// which no script does.
const RESULTS: [&str; 4] = ["success", "failure", "cancelled", "skipped"];

/// Each fixture, with the start of the code its script gives a `not_run`
/// entry in place of `trew::lanes`.
const FIXTURES: [(&str, &str); 9] = [
    ("trew", "trew::lanes"),
    ("crumbkit", "crumbkit::gates"),
    ("compliance-site", "trew::lanes"),
    ("crumbkit-ui", "crumbkit-ui::lanes"),
    ("deadband", "deadband::lanes"),
    ("flare", "flare::lanes"),
    ("flightdeck", "flightdeck::lanes"),
    ("multiverse", "multiverse::lanes"),
    ("starmap", "starmap::lanes"),
];

/// The rules crumbkit's script fails whatever its jobs did, which its
/// `crumbkit-standards.toml` records as exceptions.
const CRUMBKIT_UNMET: [&str; 3] = ["crumbkit/KIT-8", "crumbkit/KIT-USE-1", "crumbkit/KIT-USE-2"];

/// Returns the folder of the fixture `name`.
fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/compliance-results")
        .join(name)
}

/// Returns the names of the jobs that the fixture's `[[job]]` entries
/// declare, in their order.
fn job_names(standards: &trew::Standards) -> Vec<String> {
    standards.jobs.iter().map(|job| job.name.clone()).collect()
}

/// Runs the fixture's script with `args`, and returns its exit code and
/// standard output.
fn run_script(dir: &Path, args: &[String]) -> (Option<i32>, String) {
    let output = Command::new("sh")
        .arg(dir.join("compliance-results.sh"))
        .args(args)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .output()
        .unwrap();
    (
        output.status.code(),
        String::from_utf8(output.stdout).unwrap(),
    )
}

/// Returns the `needs` document of GitHub Actions for `results`, each a
/// job's name and result.
fn needs_of(results: &[(String, String)]) -> String {
    let jobs: serde_json::Map<String, Value> = results
        .iter()
        .map(|(job, result)| (job.clone(), json!({"result": result, "outputs": {}})))
        .collect();
    Value::Object(jobs).to_string()
}

/// Returns what `trew results from-jobs` prints for `needs`, or the code
/// of its refusal.
fn from_jobs(standards: &trew::Standards, needs: &str) -> Result<Value, String> {
    let found = trew::results_from_needs(standards, needs.as_bytes())
        .map_err(|error| error.code.as_str().to_owned())?;
    let printed = trew_cli::FromJobs::new(&found).to_string();
    Ok(serde_json::from_str(&printed).unwrap())
}

/// Returns the entries of `document`, a `trew/results/v1` document, by id,
/// with each code that starts with `prefix` spelled as `trew::lanes`.
fn entries(document: &Value, prefix: &str) -> BTreeMap<String, Value> {
    assert_eq!(document["schema"], "trew/results/v1");
    let mut entries = BTreeMap::new();
    for entry in document["rules"].as_array().unwrap() {
        let mut entry = entry.clone();
        if let Some(code) = entry["code"].as_str() {
            let rest = code
                .strip_prefix(prefix)
                .unwrap_or_else(|| panic!("the code {code} does not start with {prefix}"));
            entry["code"] = Value::from(format!("trew::lanes{rest}"));
        }
        let id = entry["id"].as_str().unwrap().to_owned();
        assert!(
            entries.insert(id.clone(), entry).is_none(),
            "{id} is given twice"
        );
    }
    entries
}

/// Returns every combination of `RESULTS` for `jobs`, each in the order of
/// `jobs`.
fn combinations(jobs: &[String]) -> Vec<Vec<(String, String)>> {
    let mut all = vec![Vec::new()];
    for job in jobs {
        all = all
            .into_iter()
            .flat_map(|done: Vec<(String, String)>| {
                RESULTS.iter().map(move |result| {
                    let mut next = done.clone();
                    next.push((job.clone(), (*result).to_owned()));
                    next
                })
            })
            .collect();
    }
    all
}

/// Returns the arguments that give the script `results`.
fn arguments(results: &[(String, String)]) -> Vec<String> {
    results
        .iter()
        .map(|(job, result)| format!("{job}={result}"))
        .collect()
}

/// Checks that the fixture `name`'s script and `from-jobs` agree on every
/// combination of results, and returns how many combinations it checked.
fn check_fixture(name: &str, prefix: &str) -> usize {
    let dir = fixture(name);
    let standards = trew::read(&dir).unwrap();
    let jobs = job_names(&standards);
    let all = combinations(&jobs);
    for results in &all {
        let (code, stdout) = run_script(&dir, &arguments(results));
        assert_eq!(code, Some(0), "{name}: the script refused {results:?}");
        let mut expected = entries(&serde_json::from_str(&stdout).unwrap(), prefix);
        if name == "crumbkit" {
            for id in CRUMBKIT_UNMET {
                let entry = expected.remove(id).unwrap();
                assert_eq!(entry["result"], "fail", "{name}: {id}");
            }
        }
        let printed = from_jobs(&standards, &needs_of(results))
            .unwrap_or_else(|code| panic!("{name}: from-jobs refused {results:?} with {code}"));
        assert_eq!(
            entries(&printed, "trew::lanes"),
            expected,
            "{name}: {results:?}"
        );
    }
    all.len()
}

#[test]
fn from_jobs_prints_each_scripts_entries_for_every_combination_of_results() {
    let mut checked = Vec::new();
    for (name, prefix) in FIXTURES {
        checked.push((name, check_fixture(name, prefix)));
    }
    // Four results for each job: one job is 4 combinations, six are 4,096.
    assert_eq!(
        checked,
        [
            ("trew", 16),
            ("crumbkit", 1024),
            ("compliance-site", 64),
            ("crumbkit-ui", 4),
            ("deadband", 16),
            ("flare", 4096),
            ("flightdeck", 256),
            ("multiverse", 64),
            ("starmap", 4),
        ]
    );
}

#[test]
fn from_jobs_refuses_what_each_script_refuses() {
    for (name, _) in FIXTURES {
        let dir = fixture(name);
        let standards = trew::read(&dir).unwrap();
        let jobs = job_names(&standards);
        let passing: Vec<(String, String)> = jobs
            .iter()
            .map(|job| (job.clone(), "success".to_owned()))
            .collect();
        let mut unknown_job = passing.clone();
        unknown_job.push(("ghost".to_owned(), "success".to_owned()));
        let missing_job = passing[1..].to_vec();
        let mut unknown_result = passing.clone();
        unknown_result[0].1 = "pending".to_owned();
        for (results, code) in [
            (&unknown_job, "trew::jobs::unknown_job"),
            (&missing_job, "trew::jobs::missing_job"),
            (&unknown_result, "trew::jobs::unknown_result"),
        ] {
            let (exit, stdout) = run_script(&dir, &arguments(results));
            assert_eq!(
                (exit, stdout.as_str()),
                (Some(2), ""),
                "{name}: {results:?}"
            );
            assert_eq!(
                from_jobs(&standards, &needs_of(results)),
                Err(code.to_owned()),
                "{name}: {results:?}"
            );
        }
        // The script refuses a job given twice; a `needs` document that
        // names a job twice is refused too.
        let (job, _) = &passing[0];
        let twice = format!(
            "{{\"{job}\": {{\"result\": \"success\"}}, {}",
            &needs_of(&passing)[1..]
        );
        let mut repeated = passing.clone();
        repeated.push(passing[0].clone());
        assert_eq!(
            run_script(&dir, &arguments(&repeated)),
            (Some(2), String::new())
        );
        assert_eq!(
            from_jobs(&standards, &twice),
            Err("trew::jobs::duplicate_job".to_owned()),
            "{name}"
        );
    }
}

#[test]
fn each_fixture_names_the_commit_its_script_came_from() {
    let readme = std::fs::read_to_string(fixture("README.md")).unwrap();
    for (name, _) in FIXTURES {
        let line = readme
            .lines()
            .find(|line| line.starts_with(&format!("- `{name}/`: crumbkit/{name} at ")));
        assert!(line.is_some(), "README.md names no commit for {name}");
    }
}
