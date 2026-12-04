use std::path::Path;

use super::{Declarations, StandardsError, read};
use crate::{Recorded, Registry, Rule};

/// The head of every standards.toml in these tests.
const HEAD: &str =
    "schema = \"trew/standards/v1\"\nrepository = \"acme/widgets\"\nset = \"acme/standards\"\n";

/// Writes `files`, each a path and its text, into a new directory, and
/// reads its standards.toml.
fn read_files(files: &[(&str, &str)]) -> Result<Declarations, StandardsError> {
    let dir = tempfile::tempdir().unwrap();
    for (path, text) in files {
        let path = dir.path().join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        #[expect(
            clippy::disallowed_methods,
            reason = "the test writes its fixture files"
        )]
        std::fs::write(path, text).unwrap();
    }
    read(dir.path(), &Registry::builtin())
}

/// Reads a standards.toml of `HEAD` and `body`.
fn read_body(body: &str) -> Result<Declarations, StandardsError> {
    read_files(&[("standards.toml", &format!("{HEAD}{body}"))])
}

/// Returns the code and line of the error that reading `body` gives.
fn refusal(body: &str) -> (String, Option<usize>) {
    let error = read_body(body).unwrap_err();
    (error.code.as_str().to_owned(), error.line)
}

/// A local rule with a command check.
const README: &str =
    "[[rule]]\nid = \"readme\"\ntext = \"There is a README.\"\ncheck = \"test -f README.md\"\n";

#[test]
fn a_file_with_a_rule_is_read_into_the_local_group() {
    let declarations = read_body(README).unwrap();
    assert_eq!(declarations.repository, "acme/widgets");
    assert_eq!(declarations.set, "acme/standards");
    let names: Vec<String> = declarations.rules.iter().map(Rule::name).collect();
    assert_eq!(names, ["local/readme"]);
    let groups: Vec<&str> = declarations
        .groups
        .iter()
        .map(|group| group.name.as_str())
        .collect();
    assert_eq!(groups, ["local"]);
}

#[test]
fn a_missing_file_is_refused_as_missing() {
    let error = read_files(&[]).unwrap_err();
    assert_eq!(error.code.as_str(), "trew::standards::missing");
}

#[test]
fn an_unknown_key_is_refused_at_its_line_and_its_twin_without_it_is_read() {
    assert_eq!(
        refusal(&format!("colour = \"red\"\n{README}")),
        ("trew::standards::invalid".to_owned(), Some(4))
    );
    assert!(read_body(README).is_ok());
}

#[test]
fn an_unknown_key_in_a_rule_is_refused_at_its_line() {
    let body = "[[rule]]\nid = \"readme\"\ntext = \"t\"\ncheck = \"true\"\nseverity = \"high\"\n";
    assert_eq!(
        refusal(body),
        ("trew::standards::invalid".to_owned(), Some(8))
    );
}

#[test]
fn an_unknown_check_kind_is_refused_at_its_line_and_its_known_twin_is_read() {
    let unknown = "[[rule]]\nid = \"x\"\ntext = \"t\"\ncheck = { kind = \"scanner\" }\n";
    assert_eq!(
        refusal(unknown),
        ("trew::standards::unknown_kind".to_owned(), Some(7))
    );
    let known =
        "[[rule]]\nid = \"x\"\ntext = \"t\"\ncheck = { kind = \"command\", command = \"true\" }\n";
    assert!(read_body(known).is_ok());
}

#[test]
fn a_duplicate_id_is_refused_at_its_line_and_its_twin_with_two_ids_is_read() {
    let twice = format!("{README}{README}");
    assert_eq!(
        refusal(&twice),
        ("trew::standards::duplicate_id".to_owned(), Some(9))
    );
    let two = format!("{README}{}", README.replace("\"readme\"", "\"licence\""));
    assert_eq!(read_body(&two).unwrap().rules.len(), 2);
}

#[test]
fn a_missing_adopted_file_is_refused_at_its_line_and_its_twin_that_exists_is_read() {
    let body = "[[adopt]]\nfile = \"rust-standards.toml\"\n";
    assert_eq!(
        refusal(body),
        ("trew::standards::adopted_missing".to_owned(), Some(4))
    );
    let map = "schema = \"rust-standards/adoption/v1\"\n[[binding]]\nrule = \"BASE-3\"\nchecks = [\"$ true\"]\n";
    let declarations = read_files(&[
        ("standards.toml", &format!("{HEAD}{body}")),
        ("rust-standards.toml", map),
    ])
    .unwrap();
    let names: Vec<String> = declarations.rules.iter().map(Rule::name).collect();
    assert_eq!(names, ["rust-standards/BASE-3"]);
}

#[test]
fn an_adopted_file_whose_schema_no_format_reads_is_refused() {
    let error = read_files(&[
        (
            "standards.toml",
            &format!("{HEAD}[[adopt]]\nfile = \"go.toml\"\n"),
        ),
        ("go.toml", "schema = \"go-standards/adoption/v1\"\n"),
    ])
    .unwrap_err();
    assert_eq!(error.code.as_str(), "trew::standards::unknown_format");
}

#[test]
fn a_layout_table_is_refused_as_not_supported_and_its_twin_without_it_is_read() {
    assert_eq!(
        refusal(&format!("{README}[layout]\nplans = \"plans/\"\n")),
        ("trew::standards::layout_unsupported".to_owned(), Some(8))
    );
    assert!(read_body(README).is_ok());
}

#[test]
fn another_schema_is_refused_at_its_line() {
    let error = read_files(&[(
        "standards.toml",
        "schema = \"trew/standards/v2\"\nrepository = \"acme/widgets\"\nset = \"acme/standards\"\n",
    )])
    .unwrap_err();
    assert_eq!(error.code.as_str(), "trew::standards::invalid");
    assert_eq!(error.line, Some(1));
}

#[test]
fn a_repository_name_that_the_page_cannot_read_is_refused() {
    let error = read_files(&[(
        "standards.toml",
        "schema = \"trew/standards/v1\"\nrepository = \"Acme/Widgets\"\nset = \"acme/standards\"\n",
    )])
    .unwrap_err();
    assert_eq!(error.code.as_str(), "trew::standards::invalid");
    assert_eq!(error.line, Some(2));
}

#[test]
fn a_review_entry_gives_an_adopted_rule_its_newest_review_and_maximum_age() {
    let body = "[[adopt]]\nfile = \"r.toml\"\n[[review]]\nrule = \"rust-standards/BASE-50\"\nby = \"a\"\non = 2026-01-01\n[[review]]\nrule = \"rust-standards/BASE-50\"\nby = \"b\"\non = 2026-11-20\nmax_age_days = 30\n";
    let map = "schema = \"rust-standards/adoption/v1\"\n[[binding]]\nrule = \"BASE-50\"\nchecks = [\"review\"]\n";
    let declarations = read_files(&[
        ("standards.toml", &format!("{HEAD}{body}")),
        ("r.toml", map),
    ])
    .unwrap();
    let review = &declarations.rules.first().unwrap().review;
    assert_eq!(review.reviewed.as_ref().unwrap().by, "b");
    assert_eq!(review.max_age_days, 30);
    assert_eq!(review.recorded, Recorded::Entry);
}

#[test]
fn a_review_entry_that_names_no_adopted_rule_is_refused() {
    let body = "[[review]]\nrule = \"rust-standards/BASE-50\"\nby = \"a\"\non = 2026-01-01\n";
    assert_eq!(
        refusal(body),
        ("trew::standards::invalid".to_owned(), Some(4))
    );
}

#[test]
fn a_rule_records_its_own_review_inline() {
    let body = "[[rule]]\nid = \"x\"\ntext = \"t\"\ncheck = \"review\"\nmax_age_days = 30\nreviewed = { by = \"a.person\", on = 2026-11-30 }\n";
    let declarations = read_body(body).unwrap();
    let review = &declarations.rules.first().unwrap().review;
    assert_eq!(review.reviewed.as_ref().unwrap().by, "a.person");
    assert_eq!(review.max_age_days, 30);
    assert_eq!(review.recorded, Recorded::Inline);
}

#[test]
fn an_import_with_an_unknown_kind_or_no_command_is_refused_and_its_twin_is_read() {
    assert_eq!(
        refusal("[[import]]\nname = \"scan\"\nkind = \"sarif\"\n").0,
        "trew::standards::unknown_source"
    );
    assert_eq!(
        refusal("[[import]]\nname = \"scan\"\n").0,
        "trew::standards::invalid"
    );
    let declarations = read_body("[[import]]\nname = \"scan\"\ncommand = \"./scan\"\n").unwrap();
    let import = declarations.imports.first().unwrap();
    assert_eq!(
        (import.name.as_str(), import.kind.as_str()),
        ("scan", "command")
    );
    assert!(declarations.groups.iter().any(|group| group.name == "scan"));
}

#[test]
fn an_import_named_local_is_refused() {
    assert_eq!(
        refusal("[[import]]\nname = \"local\"\ncommand = \"./scan\"\n").0,
        "trew::standards::duplicate_id"
    );
}

#[test]
fn a_rule_timeout_reaches_its_command_check() {
    let body = "[[rule]]\nid = \"x\"\ntext = \"t\"\ncheck = \"true\"\ntimeout_s = 5\n";
    let declarations = read_body(body).unwrap();
    let check = declarations.rules.first().unwrap().checks.first().unwrap();
    assert_eq!(
        check.params.get("timeout_s"),
        Some(&toml::Value::Integer(5))
    );
}

#[test]
fn the_display_names_the_file_and_line() {
    let error = read_body("colour = 1\n").unwrap_err();
    assert!(
        error.to_string().starts_with("standards.toml:4: "),
        "{error}"
    );
    assert_eq!(error.file, Path::new("standards.toml"));
}

/// A rust-standards map with one binding whose check is a command.
const MAP: &str = "schema = \"rust-standards/adoption/v1\"\n[[binding]]\nrule = \"BASE-3\"\nchecks = [\"$ true\"]\n";

#[test]
fn an_adopted_file_with_an_absolute_path_is_refused_as_outside_and_its_relative_twin_is_read() {
    let outside = tempfile::tempdir().unwrap();
    let map = outside.path().join("rust-standards.toml");
    #[expect(
        clippy::disallowed_methods,
        reason = "the test writes its fixture files"
    )]
    std::fs::write(&map, MAP).unwrap();
    let body = format!("[[adopt]]\nfile = {:?}\n", map.display().to_string());
    assert_eq!(
        refusal(&body),
        ("trew::standards::adopted_outside".to_owned(), Some(4))
    );
    let declarations = read_files(&[
        (
            "standards.toml",
            &format!("{HEAD}[[adopt]]\nfile = \"standards/rust-standards.toml\"\n"),
        ),
        ("standards/rust-standards.toml", MAP),
    ])
    .unwrap();
    let names: Vec<String> = declarations.rules.iter().map(Rule::name).collect();
    assert_eq!(names, ["rust-standards/BASE-3"]);
}

#[test]
fn an_adopted_file_with_a_parent_component_is_refused_as_outside_even_when_it_comes_back_in() {
    let error = read_files(&[
        (
            "standards.toml",
            &format!("{HEAD}[[adopt]]\nfile = \"standards/../rust-standards.toml\"\n"),
        ),
        ("rust-standards.toml", MAP),
    ])
    .unwrap_err();
    assert_eq!(error.code.as_str(), "trew::standards::adopted_outside");
    assert_eq!(error.line, Some(4));
}

#[cfg(unix)]
#[test]
fn an_adopted_file_behind_a_link_that_leaves_the_root_is_refused_and_a_link_inside_is_read() {
    let outside = tempfile::tempdir().unwrap();
    #[expect(
        clippy::disallowed_methods,
        reason = "the test writes its fixture files"
    )]
    std::fs::write(outside.path().join("rust-standards.toml"), MAP).unwrap();
    let dir = tempfile::tempdir().unwrap();
    #[expect(
        clippy::disallowed_methods,
        reason = "the test writes its fixture files"
    )]
    std::fs::write(dir.path().join("inside.toml"), MAP).unwrap();
    std::os::unix::fs::symlink(outside.path(), dir.path().join("shared")).unwrap();
    std::os::unix::fs::symlink("inside.toml", dir.path().join("linked.toml")).unwrap();
    let write = |file: &str| {
        #[expect(
            clippy::disallowed_methods,
            reason = "the test writes its fixture files"
        )]
        std::fs::write(
            dir.path().join("standards.toml"),
            format!("{HEAD}[[adopt]]\nfile = \"{file}\"\n"),
        )
        .unwrap();
    };
    write("shared/rust-standards.toml");
    let error = read(dir.path(), &Registry::builtin()).unwrap_err();
    assert_eq!(error.code.as_str(), "trew::standards::adopted_outside");
    write("linked.toml");
    assert!(read(dir.path(), &Registry::builtin()).is_ok());
}

#[test]
fn an_import_named_groups_is_refused_and_its_twin_named_scan_is_read() {
    assert_eq!(
        refusal("[[import]]\nname = \"groups\"\ncommand = \"./scan\"\n"),
        ("trew::standards::invalid".to_owned(), Some(4))
    );
    assert!(read_body("[[import]]\nname = \"scan\"\ncommand = \"./scan\"\n").is_ok());
}
