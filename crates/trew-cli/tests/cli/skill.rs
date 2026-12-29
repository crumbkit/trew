//! The skill's step 3 snippets, put together as the skill says, make a
//! repository whose pin trew judges. The test reads the binding and the
//! standards.toml of step 3 out of crates/trew-cli/skill/SKILL.md, and
//! names no standard itself: the standard's name comes from the adopted
//! file and the pin's file from the binding. The index stands in for the
//! one `scripts/write-index` writes, with one rule and its pin. Step 5's
//! local pin, read the same way, is judged from standards.toml alone, and
//! step 6's `[[job]]` turns a job's result into its rule's result.

use std::path::Path;

use std::io::Write as _;
use std::process::Stdio;

use crate::support::{assert_exit, command, header_needs_job, json_of, repository, trew};

/// What step 3 of the skill shows: the adoption map's binding and the
/// standards.toml that adopts the map.
struct StepThree {
    /// The `[[binding]]` snippet of item 1.
    binding: String,
    /// The standards.toml snippet of item 3.
    standards: String,
}

/// Returns the fenced `toml` blocks of SKILL.md's step `step`, in order.
fn toml_blocks(step: u8) -> Vec<String> {
    let skill = Path::new(env!("CARGO_MANIFEST_DIR")).join("skill/SKILL.md");
    let text = std::fs::read_to_string(skill).unwrap();
    let start = text.find(&format!("### {step}. ")).unwrap();
    let end = text.find(&format!("### {}. ", step + 1)).unwrap();
    let mut blocks = Vec::new();
    let mut block: Option<String> = None;
    for line in text[start..end].lines() {
        let line = line.trim_start();
        match (&mut block, line) {
            (None, "```toml") => block = Some(String::new()),
            (Some(done), "```") => {
                blocks.push(std::mem::take(done));
                block = None;
            }
            (Some(open), _) => {
                open.push_str(line);
                open.push('\n');
            }
            (None, _) => {}
        }
    }
    blocks
}

/// Returns the fenced `toml` blocks of step 3 of SKILL.md.
fn step_three() -> StepThree {
    let [binding, standards]: [String; 2] = toml_blocks(3)
        .try_into()
        .unwrap_or_else(|blocks| panic!("step 3 holds {blocks:?}, not two toml blocks"));
    StepThree { binding, standards }
}

/// Returns the string `key` of the first table of `array` in `document`.
fn first(document: &toml::Table, array: &str, key: &str) -> String {
    document[array].as_array().unwrap()[0][key]
        .as_str()
        .unwrap()
        .to_owned()
}

/// Writes the repository that step 3 describes, with the binding in its
/// adoption map when `bound`, and returns it with the rule's full name.
fn adopter(bound: bool) -> (tempfile::TempDir, String) {
    let step = step_three();
    let standards: toml::Table = toml::from_str(&step.standards).unwrap();
    let binding: toml::Table = toml::from_str(&step.binding).unwrap();
    let map = first(&standards, "adopt", "file");
    let index = first(&standards, "adopt", "index");
    let rule = first(&binding, "binding", "rule");
    let owner = binding["binding"].as_array().unwrap()[0]["owners"]
        .as_array()
        .unwrap()[0]
        .as_str()
        .unwrap()
        .to_owned();
    let standard = map.strip_suffix(".toml").unwrap();
    let mut map_text = format!("schema = \"{standard}/adoption/v1\"\n\n");
    if bound {
        map_text.push_str(&step.binding);
    }
    let index_text = format!(
        "schema = \"trew/index/v3\"\nstandard = \"{standard}\"\nsource = \"acme/{standard}\"\ncommit = \"1111111111111111111111111111111111111111\"\ngroups_commit = \"2222222222222222222222222222222222222222\"\n\n[groups]\n\"language-version\" = \"Language version\"\n\n[rules]\n\"{rule}\" = {{ group = \"language-version\", profile = \"base\" }}\n\n[[pin]]\nrule = \"{rule}\"\nfile = \"{owner}\"\nkey = \"toolchain.channel\"\nrelease = \"x.y.z\"\n"
    );
    let dir = repository(&[
        ("standards.toml", &step.standards),
        (&map, &map_text),
        (&index, &index_text),
        (&owner, "[toolchain]\nchannel = \"1.0.0\"\n"),
    ]);
    (dir, format!("{standard}/{rule}"))
}

/// Returns the line of `trew report --all` in `dir` that names `rule`.
fn report_line(dir: &Path, rule: &str) -> String {
    let output = trew(dir, &["report", "--all"]);
    assert_exit(&output, 0);
    let stdout = String::from_utf8(output.stdout).unwrap();
    stdout
        .lines()
        .find(|line| line.split_whitespace().nth(1) == Some(rule))
        .unwrap_or_else(|| panic!("no row of {rule} in {stdout}"))
        .to_owned()
}

#[test]
fn the_skills_step_three_snippets_make_a_repository_whose_pin_is_current() {
    let (dir, rule) = adopter(true);
    let validate = trew(dir.path(), &["validate"]);
    assert_exit(&validate, 0);
    let warnings = String::from_utf8_lossy(&validate.stderr);
    assert!(
        !warnings.contains("index_absent") && !warnings.contains("not_indexed"),
        "{warnings}"
    );
    let list = trew(dir.path(), &["list"]);
    assert_exit(&list, 0);
    assert!(
        String::from_utf8_lossy(&list.stdout).contains(&rule),
        "trew list does not show {rule}"
    );
    let line = report_line(dir.path(), &rule);
    assert!(line.starts_with("current"), "{line}");
}

#[test]
fn without_the_skills_binding_the_pin_is_not_reported() {
    let (dir, rule) = adopter(false);
    let line = report_line(dir.path(), &rule);
    assert!(line.starts_with("not_reported"), "{line}");
}

#[test]
fn the_skills_step_five_local_pin_is_current_from_standards_toml_alone() {
    let [local]: [String; 1] = toml_blocks(5)
        .try_into()
        .unwrap_or_else(|blocks| panic!("step 5 holds {blocks:?}, not one toml block"));
    let pin: toml::Table = toml::from_str(&local).unwrap();
    let group = first(&pin, "group", "name");
    let entry = &pin["group"].as_array().unwrap()[0]["pin"]
        .as_array()
        .unwrap()[0];
    let rule = entry["rule"].as_str().unwrap();
    let file = entry["file"].as_str().unwrap();
    let standards = format!(
        "schema = \"trew/standards/v3\"\nrepository = \"acme/widgets\"\nset = \"crumbkit/standards\"\n\n{local}"
    );
    let dir = repository(&[("standards.toml", &standards), (file, "1.0.0\n")]);
    let validate = trew(dir.path(), &["validate"]);
    assert_exit(&validate, 0);
    let line = report_line(dir.path(), &format!("{group}/{rule}"));
    assert!(line.starts_with("current"), "{line}");
}

/// Returns a repository whose standards.toml is a head of `schema` and
/// step 6's `[[rule]]` and `[[job]]` entries, with the first job's name.
fn job_adopter(schema: &str) -> (tempfile::TempDir, String) {
    let [jobs]: [String; 1] = toml_blocks(6)
        .try_into()
        .unwrap_or_else(|blocks| panic!("step 6 holds {blocks:?}, not one toml block"));
    let table: toml::Table = toml::from_str(&jobs).unwrap();
    let name = first(&table, "job", "name");
    let standards = format!(
        "schema = \"{schema}\"\nrepository = \"acme/widgets\"\nset = \"crumbkit/standards\"\n\n{jobs}"
    );
    (repository(&[("standards.toml", &standards)]), name)
}

#[test]
fn the_skills_step_six_job_turns_its_jobs_failure_into_its_rules_failure() {
    let (dir, name) = job_adopter("trew/standards/v3");
    let validate = trew(dir.path(), &["validate"]);
    assert_exit(&validate, 0);
    let mut child = command(dir.path(), &["results", "from-jobs", "--needs", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let needs = format!(
        "{{\"{name}\": {{\"result\": \"failure\", \"outputs\": {{}}}}, \"contract\": {{\"result\": \"success\", \"outputs\": {{}}}}}}"
    );
    child
        .stdin
        .take()
        .unwrap()
        .write_all(needs.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert_exit(&output, 0);
    let rules = &json_of(&output)["rules"];
    assert_eq!(rules[0]["id"], "local/tests", "{rules:#}");
    assert_eq!(rules[0]["result"], "fail", "{rules:#}");
    assert_eq!(rules[1]["id"], "local/contract", "{rules:#}");
    assert_eq!(rules[1]["result"], "pass", "{rules:#}");
}

#[test]
fn the_skills_step_six_job_in_a_v2_file_is_refused() {
    let (dir, _) = job_adopter("trew/standards/v2");
    let validate = trew(dir.path(), &["validate"]);
    assert_exit(&validate, 1);
    let stderr = String::from_utf8_lossy(&validate.stderr);
    assert!(stderr.contains("trew::standards::invalid"), "{stderr}");
}

/// Returns the first fenced `yaml` block of SKILL.md's step 6, as written.
fn step_six_yaml() -> String {
    let skill = Path::new(env!("CARGO_MANIFEST_DIR")).join("skill/SKILL.md");
    let text = std::fs::read_to_string(skill).unwrap();
    let start = text.find("### 6. ").unwrap();
    let end = text.find("### 7. ").unwrap();
    let step = &text[start..end];
    let open = step.find("```yaml\n").expect("step 6 holds no yaml block") + "```yaml\n".len();
    let close = open + step[open..].find("```").unwrap();
    step[open..close].to_owned()
}

#[test]
fn the_skills_caller_job_is_the_one_the_workflow_header_shows() {
    assert_eq!(step_six_yaml(), header_needs_job());
}
