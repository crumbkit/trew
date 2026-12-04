//! A team's own check kind and format, registered through the public API
//! as a team's binary would, and a registration whose name is taken.

#![cfg(test)]

use jiff::civil::date;
use trew::{
    AdoptedFile, Check, CheckContext, CheckKind, Code, ExtensionError, Format, Outcome, Registry,
    Rule, RunOptions, Sort,
};

/// Passes when the file that `path` names exists.
struct FileExists;

impl CheckKind for FileExists {
    fn name(&self) -> &str {
        "file-exists"
    }

    fn validate(&self, params: &trew::toml::Table) -> Result<(), String> {
        match params.get("path") {
            Some(trew::toml::Value::String(_)) => Ok(()),
            _ => Err("file-exists needs a `path` string".to_owned()),
        }
    }

    fn describe(&self, check: &Check) -> String {
        format!("file-exists {}", path_of(check))
    }

    fn run(
        &self,
        check: &Check,
        _rule: &Rule,
        context: &CheckContext<'_>,
    ) -> Result<Outcome, ExtensionError> {
        let path = path_of(check);
        Ok(if context.root.join(path).exists() {
            Outcome::Pass
        } else {
            Outcome::Fail {
                output: format!("{path} is missing"),
            }
        })
    }
}

/// Returns the `path` parameter of `check`.
fn path_of(check: &Check) -> &str {
    check
        .params
        .get("path")
        .and_then(trew::toml::Value::as_str)
        .unwrap_or_default()
}

/// Reads `team/checklist/v1`: each `[files]` key is a rule that the file it
/// names exists.
struct Checklist;

impl Format for Checklist {
    fn schema(&self) -> &str {
        "team/checklist/v1"
    }

    fn read(&self, file: &AdoptedFile<'_>) -> Result<Vec<Rule>, ExtensionError> {
        let table: trew::toml::Table = file.text().parse().map_err(|error| {
            ExtensionError::new(
                Code::new("team::formats::invalid").unwrap(),
                format!("{error}"),
            )
        })?;
        let files = table
            .get("files")
            .and_then(trew::toml::Value::as_table)
            .cloned()
            .unwrap_or_default();
        Ok(files
            .iter()
            .map(|(id, path)| {
                let path = path.as_str().unwrap_or_default();
                Rule::new("checklist", id.clone(), format!("{path} exists."))
                    .check(Check::new("file-exists").param("path", path))
            })
            .collect())
    }
}

/// Writes `files` into a new directory.
fn repository(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (path, text) in files {
        #[expect(
            clippy::disallowed_methods,
            reason = "the test writes its fixture files"
        )]
        std::fs::write(dir.path().join(path), text).unwrap();
    }
    dir
}

#[test]
fn a_custom_format_and_check_kind_registered_through_the_registry_read_and_run() {
    let dir = repository(&[
        (
            "standards.toml",
            "schema = \"trew/standards/v1\"\nrepository = \"acme/widgets\"\nset = \"acme/standards\"\n\n[[adopt]]\nfile = \"checklist.toml\"\n\n[[rule]]\nid = \"licence\"\ntext = \"There is a licence.\"\ncheck = { kind = \"file-exists\", path = \"LICENSE\" }\n",
        ),
        (
            "checklist.toml",
            "schema = \"team/checklist/v1\"\n[files]\nreadme = \"README.md\"\nchangelog = \"CHANGELOG.md\"\n",
        ),
        ("README.md", "hi"),
        ("LICENSE", "MIT"),
    ]);
    let registry = Registry::builtin().format(Checklist).check(FileExists);
    assert!(registry.duplicates().is_empty());
    let declarations = trew::read(dir.path(), &registry).unwrap();
    let results = trew::run(
        &declarations,
        &registry,
        &RunOptions::new(dir.path(), date(2026, 12, 3)),
    );
    let found: Vec<(String, &Outcome)> = results
        .rules
        .iter()
        .map(|rule| (rule.name(), &rule.outcome))
        .collect();
    assert_eq!(
        found,
        [
            (
                "checklist/changelog".to_owned(),
                &Outcome::Fail {
                    output: "CHANGELOG.md is missing".to_owned()
                }
            ),
            ("checklist/readme".to_owned(), &Outcome::Pass),
            ("local/licence".to_owned(), &Outcome::Pass),
        ]
    );
    assert_eq!(
        results.rules.first().unwrap().checks,
        ["file-exists CHANGELOG.md"]
    );
}

#[test]
fn a_custom_check_kind_refuses_its_parameters_when_standards_toml_is_read() {
    let dir = repository(&[(
        "standards.toml",
        "schema = \"trew/standards/v1\"\nrepository = \"acme/widgets\"\nset = \"acme/standards\"\n[[rule]]\nid = \"licence\"\ntext = \"t\"\ncheck = { kind = \"file-exists\" }\n",
    )]);
    let registry = Registry::builtin().check(FileExists);
    let error = trew::read(dir.path(), &registry).unwrap_err();
    assert_eq!(error.code.as_str(), "trew::standards::invalid");
    assert_eq!(error.line, Some(7));
    assert!(error.message.contains("needs a `path`"), "{error}");
}

#[test]
fn a_second_check_kind_or_format_with_a_taken_name_is_refused() {
    let registry = Registry::builtin()
        .check(FileExists)
        .check(FileExists)
        .format(Checklist)
        .format(Checklist);
    let duplicates: Vec<(Sort, &str)> = registry
        .duplicates()
        .iter()
        .map(|duplicate| (duplicate.sort, duplicate.name.as_str()))
        .collect();
    assert_eq!(
        duplicates,
        [
            (Sort::Check, "file-exists"),
            (Sort::Format, "team/checklist/v1")
        ]
    );
}

/// Reads `team/grouped/v1`: one rule in the group that the file's `group`
/// names.
struct Grouped;

impl Format for Grouped {
    fn schema(&self) -> &str {
        "team/grouped/v1"
    }

    fn read(&self, file: &AdoptedFile<'_>) -> Result<Vec<Rule>, ExtensionError> {
        let table: trew::toml::Table = file.text().parse().map_err(|error| {
            ExtensionError::new(
                Code::new("team::formats::invalid").unwrap(),
                format!("{error}"),
            )
        })?;
        let group = table
            .get("group")
            .and_then(trew::toml::Value::as_str)
            .unwrap_or_default();
        Ok(vec![
            Rule::new(group, "readme", "There is a README.")
                .check(Check::new("file-exists").param("path", "README.md")),
        ])
    }
}

#[test]
fn a_format_that_gives_the_group_groups_is_refused_and_its_twin_with_another_group_is_read() {
    let standards = "schema = \"trew/standards/v1\"\nrepository = \"acme/widgets\"\nset = \"acme/standards\"\n[[adopt]]\nfile = \"grouped.toml\"\n";
    let registry = || Registry::builtin().format(Grouped).check(FileExists);
    let refused = repository(&[
        ("standards.toml", standards),
        (
            "grouped.toml",
            "schema = \"team/grouped/v1\"\ngroup = \"groups\"\n",
        ),
    ]);
    let error = trew::read(refused.path(), &registry()).unwrap_err();
    assert_eq!(error.code.as_str(), "trew::standards::adopted_invalid");
    let admitted = repository(&[
        ("standards.toml", standards),
        (
            "grouped.toml",
            "schema = \"team/grouped/v1\"\ngroup = \"team\"\n",
        ),
    ]);
    let declarations = trew::read(admitted.path(), &registry()).unwrap();
    assert_eq!(declarations.rules.first().unwrap().name(), "team/readme");
}
