use std::path::Path;

use super::{Standards, StandardsError, read, size_warnings};
use crate::Rule;

/// The head of every standards.toml in these tests.
const HEAD: &str =
    "schema = \"trew/standards/v1\"\nrepository = \"acme/widgets\"\nset = \"acme/standards\"\n";

/// Writes `files`, each a path and its text, into a new directory, and
/// reads its standards.toml.
fn read_files(files: &[(&str, &str)]) -> Result<Standards, StandardsError> {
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
    read(dir.path())
}

/// Reads a standards.toml of `HEAD` and `body`.
fn read_body(body: &str) -> Result<Standards, StandardsError> {
    read_files(&[("standards.toml", &format!("{HEAD}{body}"))])
}

/// Returns the code and line of the error that reading `body` gives.
fn refusal(body: &str) -> (String, Option<usize>) {
    let error = read_body(body).unwrap_err();
    (error.code.as_str().to_owned(), error.line)
}

/// A local rule.
const README: &str =
    "[[rule]]\nid = \"readme\"\ntext = \"There is a README.\"\ncheck = \"scripts/readme\"\n";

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
fn a_check_is_text_that_trew_keeps_and_a_check_table_is_refused() {
    let declarations = read_body(README).unwrap();
    assert_eq!(declarations.rules.first().unwrap().check, "scripts/readme");
    let table = "[[rule]]\nid = \"x\"\ntext = \"t\"\ncheck = { kind = \"command\" }\n";
    assert_eq!(refusal(table).0, "trew::standards::invalid");
}

#[test]
fn an_empty_check_is_refused_and_its_twin_with_text_is_read() {
    let empty = "[[rule]]\nid = \"x\"\ntext = \"t\"\ncheck = \" \"\n";
    assert_eq!(
        refusal(empty),
        ("trew::standards::invalid".to_owned(), Some(4))
    );
    assert!(read_body(&empty.replace("\" \"", "\"scripts/x\"")).is_ok());
}

#[test]
fn a_timeout_is_an_unknown_key_now_that_trew_runs_nothing() {
    let body = "[[rule]]\nid = \"x\"\ntext = \"t\"\ncheck = \"true\"\ntimeout_s = 5\n";
    assert_eq!(refusal(body).0, "trew::standards::invalid");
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
    let body = "[[adopt]]\nfile = \"example-standards.toml\"\n";
    assert_eq!(
        refusal(body),
        ("trew::standards::adopted_missing".to_owned(), Some(4))
    );
    let map = "schema = \"example-standards/adoption/v1\"\n[[binding]]\nrule = \"BASE-3\"\nchecks = [\"$ true\"]\n";
    let declarations = read_files(&[
        ("standards.toml", &format!("{HEAD}{body}")),
        ("example-standards.toml", map),
    ])
    .unwrap();
    let names: Vec<String> = declarations.rules.iter().map(Rule::name).collect();
    assert_eq!(names, ["example-standards/BASE-3"]);
}

/// An adoption map that binds BASE-3 once.
const BASE_3: &str =
    "schema = \"example-standards/adoption/v1\"\n[[binding]]\nrule = \"BASE-3\"\nnote = \"One.\"\n";

#[test]
fn a_rule_bound_twice_in_one_map_is_read_as_one_rule_and_its_twin_bound_in_two_maps_is_a_duplicate()
{
    let one_map = format!("{BASE_3}[[binding]]\nrule = \"BASE-3\"\nnote = \"Two.\"\n");
    let declarations = read_files(&[
        (
            "standards.toml",
            &format!("{HEAD}[[adopt]]\nfile = \"a.toml\"\n"),
        ),
        ("a.toml", &one_map),
    ])
    .unwrap();
    let rules: Vec<(String, &str)> = declarations
        .rules
        .iter()
        .map(|rule| (rule.name(), rule.text.as_str()))
        .collect();
    assert_eq!(
        rules,
        [("example-standards/BASE-3".to_owned(), "One. Two.")]
    );
    let error = read_files(&[
        (
            "standards.toml",
            &format!("{HEAD}[[adopt]]\nfile = \"a.toml\"\n[[adopt]]\nfile = \"b.toml\"\n"),
        ),
        ("a.toml", BASE_3),
        ("b.toml", BASE_3),
    ])
    .unwrap_err();
    assert_eq!(
        (error.code.as_str(), error.line),
        ("trew::standards::duplicate_id", Some(6))
    );
}

#[test]
fn an_adopted_file_whose_schema_is_not_a_version_1_adoption_map_is_refused() {
    let error = read_files(&[
        (
            "standards.toml",
            &format!("{HEAD}[[adopt]]\nfile = \"other.toml\"\n"),
        ),
        ("other.toml", "schema = \"other-standards/adoption/v2\"\n"),
    ])
    .unwrap_err();
    assert_eq!(error.code.as_str(), "trew::standards::unknown_format");
}

#[test]
fn another_schema_is_refused_at_its_line() {
    let error = read_files(&[(
        "standards.toml",
        "schema = \"trew/standards/v4\"\nrepository = \"acme/widgets\"\nset = \"acme/standards\"\n",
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
    let body = "[[adopt]]\nfile = \"r.toml\"\n[[review]]\nrule = \"example-standards/BASE-50\"\nby = \"a\"\non = 2026-01-01\n[[review]]\nrule = \"example-standards/BASE-50\"\nby = \"b\"\non = 2026-11-20\nmax_age_days = 30\n";
    let map = "schema = \"example-standards/adoption/v1\"\n[[binding]]\nrule = \"BASE-50\"\nchecks = [\"review\"]\n";
    let declarations = read_files(&[
        ("standards.toml", &format!("{HEAD}{body}")),
        ("r.toml", map),
    ])
    .unwrap();
    let rule = declarations.rules.first().unwrap();
    assert_eq!(rule.newest_review().unwrap().by, "b");
    assert_eq!(rule.review_max_age_days(), 30);
}

#[test]
fn a_review_of_an_undeclared_rule_is_refused_and_its_twin_of_a_declared_rule_is_read() {
    let body = |rule: &str| {
        format!("{README}[[review]]\nrule = \"{rule}\"\nby = \"a\"\non = 2026-01-01\n")
    };
    assert_eq!(
        refusal(&body("local/licence")),
        ("trew::standards::unknown_rule".to_owned(), Some(8))
    );
    // `trew list` reads the same refused file, so the message must not
    // send the caller there.
    let message = read_body(&body("local/licence")).unwrap_err().message;
    assert!(!message.contains("trew list"), "{message}");
    assert!(
        message.contains("by its full name, such as local/readme"),
        "{message}"
    );
    let declarations = read_body(&body("local/readme")).unwrap();
    let rule = declarations.rules.first().unwrap();
    assert_eq!(rule.newest_review().unwrap().by, "a");
}

#[test]
fn a_maximum_age_of_0_is_refused_and_its_twin_of_1_is_read() {
    let body = |days: u32| format!("{README}max_age_days = {days}\n");
    assert_eq!(refusal(&body(0)).0, "trew::standards::invalid");
    assert_eq!(
        read_body(&body(1))
            .unwrap()
            .rules
            .first()
            .unwrap()
            .max_age_days,
        1
    );
}

#[test]
fn a_rule_records_its_own_review_inline() {
    let body = "[[rule]]\nid = \"x\"\ntext = \"t\"\ncheck = \"review\"\nmax_age_days = 30\nreviewed = { by = \"a.person\", on = 2026-11-30 }\n";
    let declarations = read_body(body).unwrap();
    let rule = declarations.rules.first().unwrap();
    assert_eq!(rule.newest_review().unwrap().by, "a.person");
    assert_eq!(rule.max_age_days, 30);
}

#[test]
fn a_group_is_read_between_the_adopted_and_concern_groups_and_local_with_its_title() {
    let declarations = read_files(&[
        (
            "standards.toml",
            &format!(
                "{HEAD}[[adopt]]\nfile = \"r.toml\"\nindex = \"r-index.toml\"\n[[group]]\nname = \"scan\"\ntitle = \"Secret scan\"\n[[group]]\nname = \"audit\"\n"
            ),
        ),
        ("r.toml", MAP),
        ("r-index.toml", INDEX),
    ])
    .unwrap();
    let groups: Vec<(&str, &str, bool)> = declarations
        .groups
        .iter()
        .map(|group| (group.name.as_str(), group.title.as_str(), group.supplied))
        .collect();
    assert_eq!(
        groups,
        [
            ("example-standards", "example-standards", false),
            ("security", "Secrets and safety", false),
            ("language-version", "Language version", false),
            ("testing", "Tests", false),
            ("scan", "Secret scan", true),
            ("audit", "audit", true),
            ("local", "Local rules", false),
        ]
    );
}

#[test]
fn a_group_named_twice_is_refused_as_a_duplicate_and_its_twin_with_two_names_is_read() {
    let body =
        |second: &str| format!("[[group]]\nname = \"scan\"\n[[group]]\nname = \"{second}\"\n");
    assert_eq!(
        refusal(&body("scan")),
        ("trew::standards::duplicate_id".to_owned(), Some(7))
    );
    assert_eq!(read_body(&body("audit")).unwrap().groups.len(), 3);
}

#[test]
fn a_group_named_local_or_groups_is_refused_and_its_twin_named_scan_is_read() {
    for name in ["local", "groups"] {
        assert_eq!(
            refusal(&format!("[[group]]\nname = \"{name}\"\n")),
            ("trew::standards::invalid".to_owned(), Some(5))
        );
    }
    assert!(read_body("[[group]]\nname = \"scan\"\n").is_ok());
}

#[test]
fn a_group_named_as_an_adopted_standard_is_refused_as_a_duplicate() {
    let error = read_files(&[
        (
            "standards.toml",
            &format!(
                "{HEAD}[[adopt]]\nfile = \"r.toml\"\n[[group]]\nname = \"example-standards\"\n"
            ),
        ),
        ("r.toml", MAP),
    ])
    .unwrap_err();
    assert_eq!(error.code.as_str(), "trew::standards::duplicate_id");
}

#[test]
fn a_layout_names_its_folders_and_a_missing_folder_is_refused_beside_its_twin_that_exists() {
    let body = "[layout]\nplans = \"docs/plans\"\nadrs = \"docs/adr\"\ndocs = \"docs\"\nmax_words = 1600\n";
    assert_eq!(
        read_files(&[
            ("standards.toml", &format!("{HEAD}{body}")),
            ("docs/plans/x.md", "x")
        ])
        .unwrap_err()
        .code
        .as_str(),
        "trew::standards::layout_missing"
    );
    let declarations = read_files(&[
        ("standards.toml", &format!("{HEAD}{body}")),
        ("docs/plans/x.md", "x"),
        ("docs/adr/x.md", "x"),
    ])
    .unwrap();
    let layout = declarations.layout.unwrap();
    assert_eq!(layout.plans.as_deref(), Some(Path::new("docs/plans")));
    assert_eq!(layout.max_words, Some(1600));
    assert_eq!(layout.folders().len(), 3);
}

#[test]
fn a_layout_folder_outside_the_repository_is_refused_and_its_twin_inside_is_read() {
    assert_eq!(
        refusal("[layout]\ndocs = \"../docs\"\n").0,
        "trew::standards::invalid"
    );
    assert!(
        read_files(&[
            (
                "standards.toml",
                &format!("{HEAD}[layout]\ndocs = \"docs\"\n")
            ),
            ("docs/a.md", "a")
        ])
        .is_ok()
    );
}

#[test]
fn an_unknown_layout_key_is_refused_and_its_twin_is_read() {
    assert_eq!(
        refusal("[layout]\nspecs = \"specs\"\n"),
        ("trew::standards::invalid".to_owned(), Some(5))
    );
    assert!(read_body("[layout]\nmax_words = 10\n").is_ok());
}

/// Writes `files` into a new directory and returns the size warnings of
/// its layout of `docs` with `max_words` of 10.
fn sizes(files: &[(&str, &str)]) -> Vec<(String, usize)> {
    let dir = tempfile::tempdir().unwrap();
    let mut files = files.to_vec();
    let standards = format!("{HEAD}[layout]\ndocs = \"docs\"\nmax_words = 10\n");
    files.push(("standards.toml", standards.as_str()));
    for (path, text) in &files {
        let path = dir.path().join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        #[expect(
            clippy::disallowed_methods,
            reason = "the test writes its fixture files"
        )]
        std::fs::write(path, text).unwrap();
    }
    let layout = read(dir.path()).unwrap().layout.unwrap();
    size_warnings(dir.path(), &layout)
        .unwrap()
        .into_iter()
        .map(|warning| (warning.file.display().to_string(), warning.words))
        .collect()
}

#[test]
fn a_layout_file_past_80_percent_of_max_words_warns_and_its_twin_at_80_percent_does_not() {
    let nine = "one two three four five six seven eight nine";
    let eight = "one two three four five six seven eight";
    assert_eq!(
        sizes(&[
            ("docs/a.md", nine),
            ("docs/deep/b.md", eight),
            ("docs/c.txt", nine)
        ]),
        [("docs/a.md".to_owned(), 9)]
    );
}

#[test]
fn a_layout_without_max_words_never_warns() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("docs")).unwrap();
    let layout = super::Layout {
        docs: Some("docs".into()),
        ..super::Layout::default()
    };
    assert!(size_warnings(dir.path(), &layout).unwrap().is_empty());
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

/// A example-standards map with one binding whose check is a command.
const MAP: &str = "schema = \"example-standards/adoption/v1\"\n[[binding]]\nrule = \"BASE-3\"\nchecks = [\"$ true\"]\n";

#[test]
fn an_adopted_file_with_an_absolute_path_is_refused_as_outside_and_its_relative_twin_is_read() {
    let outside = tempfile::tempdir().unwrap();
    let map = outside.path().join("example-standards.toml");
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
            &format!("{HEAD}[[adopt]]\nfile = \"standards/example-standards.toml\"\n"),
        ),
        ("standards/example-standards.toml", MAP),
    ])
    .unwrap();
    let names: Vec<String> = declarations.rules.iter().map(Rule::name).collect();
    assert_eq!(names, ["example-standards/BASE-3"]);
}

#[test]
fn an_adopted_file_with_a_parent_component_is_refused_as_outside_even_when_it_comes_back_in() {
    let error = read_files(&[
        (
            "standards.toml",
            &format!("{HEAD}[[adopt]]\nfile = \"standards/../example-standards.toml\"\n"),
        ),
        ("example-standards.toml", MAP),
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
    std::fs::write(outside.path().join("example-standards.toml"), MAP).unwrap();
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
    write("shared/example-standards.toml");
    let error = read(dir.path()).unwrap_err();
    assert_eq!(error.code.as_str(), "trew::standards::adopted_outside");
    write("linked.toml");
    assert!(read(dir.path()).is_ok());
}

/// Returns a standards.toml body with the rule `local/readme` and two
/// reviews of it: one on 2026-01-01 with `max_age_days = 1000` and one on
/// 2026-06-01 without it, the older first when `older_first` is true.
fn two_reviews(older_first: bool) -> String {
    let older =
        "[[review]]\nrule = \"local/readme\"\nby = \"a\"\non = 2026-01-01\nmax_age_days = 1000\n";
    let newer = "[[review]]\nrule = \"local/readme\"\nby = \"b\"\non = 2026-06-01\n";
    if older_first {
        format!("{README}{older}{newer}")
    } else {
        format!("{README}{newer}{older}")
    }
}

#[test]
fn the_newest_review_without_its_own_age_takes_the_rules_age_in_either_order() {
    for older_first in [true, false] {
        let standards = read_body(&two_reviews(older_first)).unwrap();
        let rule = standards.rules.first().unwrap();
        assert_eq!(
            rule.newest_review().unwrap().by,
            "b",
            "older_first {older_first}"
        );
        assert_eq!(rule.review_max_age_days(), 90, "older_first {older_first}");
        assert_eq!(rule.reviews.len(), 2);
        let judged = crate::judge(
            &standards,
            &crate::Supplied::default(),
            jiff::civil::date(2026, 12, 4),
        );
        assert_eq!(
            judged.first().unwrap().verdict,
            crate::Verdict::Stale,
            "older_first {older_first}"
        );
    }
}

#[test]
fn the_newest_review_with_its_own_age_keeps_it_in_either_order() {
    let older = "[[review]]\nrule = \"local/readme\"\nby = \"a\"\non = 2026-01-01\n";
    let newer =
        "[[review]]\nrule = \"local/readme\"\nby = \"b\"\non = 2026-06-01\nmax_age_days = 1000\n";
    for body in [
        format!("{README}{older}{newer}"),
        format!("{README}{newer}{older}"),
    ] {
        let standards = read_body(&body).unwrap();
        let rule = standards.rules.first().unwrap();
        assert_eq!(rule.review_max_age_days(), 1000);
        assert_eq!(rule.max_age_days, 90);
    }
}

#[test]
fn of_two_reviews_on_one_day_the_shorter_age_applies_in_either_order() {
    let short =
        "[[review]]\nrule = \"local/readme\"\nby = \"a\"\non = 2026-06-01\nmax_age_days = 10\n";
    let long =
        "[[review]]\nrule = \"local/readme\"\nby = \"b\"\non = 2026-06-01\nmax_age_days = 1000\n";
    for body in [
        format!("{README}{short}{long}"),
        format!("{README}{long}{short}"),
    ] {
        let standards = read_body(&body).unwrap();
        assert_eq!(standards.rules.first().unwrap().review_max_age_days(), 10);
    }
}

#[test]
fn of_two_reviews_on_one_day_with_one_age_the_first_reviewer_by_name_is_newest_in_either_order() {
    let review =
        |by: &str| format!("[[review]]\nrule = \"local/readme\"\nby = \"{by}\"\non = 2026-06-01\n");
    let (b, a) = (review("b.person"), review("a.person"));
    for body in [format!("{README}{b}{a}"), format!("{README}{a}{b}")] {
        let standards = read_body(&body).unwrap();
        let rule = standards.rules.first().unwrap();
        assert_eq!(rule.newest_review().unwrap().by, "a.person", "{body}");
    }
}

#[test]
fn a_rule_age_over_the_cap_is_refused_and_its_twin_at_the_cap_is_read() {
    let body = |days: u32| format!("{README}max_age_days = {days}\n");
    let (code, line) = refusal(&body(crate::MAX_AGE_DAYS_CAP + 1));
    assert_eq!(code, "trew::standards::invalid");
    assert_eq!(line, Some(4));
    let standards = read_body(&body(crate::MAX_AGE_DAYS_CAP)).unwrap();
    assert_eq!(
        standards.rules.first().unwrap().max_age_days,
        crate::MAX_AGE_DAYS_CAP
    );
}

#[test]
fn a_review_age_over_the_cap_is_refused_and_its_twin_at_the_cap_is_read() {
    let body = |days: u32| {
        format!(
            "{README}[[review]]\nrule = \"local/readme\"\nby = \"a\"\non = 2026-01-01\nmax_age_days = {days}\n"
        )
    };
    assert_eq!(
        refusal(&body(crate::MAX_AGE_DAYS_CAP + 1)).0,
        "trew::standards::invalid"
    );
    let standards = read_body(&body(crate::MAX_AGE_DAYS_CAP)).unwrap();
    assert_eq!(
        standards.rules.first().unwrap().review_max_age_days(),
        crate::MAX_AGE_DAYS_CAP
    );
}

#[test]
fn the_schema_caps_each_maximum_age_at_the_same_number_as_the_reader() {
    let schema = crate::standards_schema();
    let text = serde_json::to_string(&schema).unwrap();
    let cap = format!("\"maximum\":{}", crate::MAX_AGE_DAYS_CAP);
    assert_eq!(text.matches(&cap).count(), 2, "{text}");
}

#[test]
fn the_adopted_files_are_kept_in_adopt_order() {
    let standards = read_files(&[
        (
            "standards.toml",
            &format!("{HEAD}[[adopt]]\nfile = \"r.toml\"\n"),
        ),
        ("r.toml", MAP),
    ])
    .unwrap();
    assert_eq!(standards.adopted, [Path::new("r.toml")]);
}

/// Returns an adoption map that binds each of `rules`.
fn map_binding(schema: &str, rules: &[&str]) -> String {
    let mut map = format!("schema = \"{schema}\"\n");
    for rule in rules {
        map.push_str(&format!("[[binding]]\nrule = \"{rule}\"\n"));
    }
    map
}

/// Reads a standards.toml of `HEAD`, an `[[adopt]]` of `r.toml` with the
/// index [`INDEX`] and `body`, beside `r.toml` holding `map`.
fn read_adopting(map: &str, body: &str) -> Standards {
    read_files(&[
        (
            "standards.toml",
            &format!("{HEAD}[[adopt]]\nfile = \"r.toml\"\nindex = \"r-index.toml\"\n{body}"),
        ),
        ("r.toml", map),
        ("r-index.toml", INDEX),
    ])
    .unwrap()
}

/// The index of example-standards: BASE-3 in `security`, BASE-58 and
/// LIB-4 in `language-version`, and BASE-7 in `testing`.
const INDEX: &str = "schema = \"trew/index/v3\"\nstandard = \"example-standards\"\nsource = \"acme/example-standards\"\ncommit = \"3ecc7f5764b4cb3b0be4a3327b21512e0a1c1361\"\ngroups_commit = \"6d822f58355cab131b73bda9e203ab07e2214675\"\n\n[groups]\n\"language-version\" = \"Language version\"\n\"security\" = \"Secrets and safety\"\n\"testing\" = \"Tests\"\n\n[rules]\n\"BASE-3\" = { group = \"security\", profile = \"base\" }\n\"BASE-7\" = { group = \"testing\", profile = \"base\" }\n\"BASE-58\" = { group = \"language-version\", profile = \"base\" }\n\"LIB-4\" = { group = \"language-version\", profile = \"library\" }\n";

/// Returns each group's name and title.
fn groups_of(standards: &Standards) -> Vec<(&str, &str)> {
    standards
        .groups
        .iter()
        .map(|group| (group.name.as_str(), group.title.as_str()))
        .collect()
}

#[test]
fn a_bound_adopted_rule_carries_its_concern_group_and_its_twin_missing_from_the_index_warns() {
    let map = map_binding("example-standards/adoption/v1", &["BASE-58", "BASE-9999"]);
    let standards = read_adopting(&map, "");
    let concerns: Vec<(String, Option<&str>)> = standards
        .rules
        .iter()
        .map(|rule| (rule.name(), rule.concern.as_deref()))
        .collect();
    assert_eq!(
        concerns,
        [
            (
                "example-standards/BASE-58".to_owned(),
                Some("language-version")
            ),
            ("example-standards/BASE-9999".to_owned(), None),
        ]
    );
    let warnings: Vec<(&str, Option<usize>)> = standards
        .warnings
        .iter()
        .map(|warning| (warning.code.as_str(), warning.line))
        .collect();
    assert_eq!(warnings, [("trew::standards::not_indexed", Some(4))]);
    let message = &standards.warnings.first().unwrap().message;
    assert!(message.contains("example-standards/BASE-9999"), "{message}");
    assert!(
        message.contains("3ecc7f5764b4cb3b0be4a3327b21512e0a1c1361"),
        "{message}"
    );
    let indexed = read_adopting(
        &map_binding("example-standards/adoption/v1", &["BASE-58"]),
        "",
    );
    assert_eq!(indexed.warnings, []);
}

#[test]
fn a_concern_group_follows_the_standards_in_the_order_of_its_first_bound_and_then_unbound_member() {
    let standards = read_adopting(
        &map_binding("example-standards/adoption/v1", &["BASE-58", "LIB-4"]),
        "",
    );
    assert_eq!(
        groups_of(&standards),
        [
            ("example-standards", "example-standards"),
            ("language-version", "Language version"),
            ("security", "Secrets and safety"),
            ("testing", "Tests"),
            ("local", "Local rules"),
        ]
    );
    let unbound = read_adopting(
        &map_binding("example-standards/adoption/v1", &["BASE-9999"]),
        "",
    );
    assert_eq!(
        groups_of(&unbound),
        [
            ("example-standards", "example-standards"),
            ("security", "Secrets and safety"),
            ("language-version", "Language version"),
            ("testing", "Tests"),
            ("local", "Local rules")
        ]
    );
}

#[test]
fn a_group_named_with_an_indexed_concern_group_is_that_group_with_the_index_title() {
    let map = map_binding("example-standards/adoption/v1", &["BASE-58"]);
    for body in [
        "[[group]]\nname = \"language-version\"\n",
        "[[group]]\nname = \"language-version\"\ntitle = \"Language version\"\n",
    ] {
        let standards = read_adopting(&map, body);
        assert_eq!(
            groups_of(&standards),
            [
                ("example-standards", "example-standards"),
                ("security", "Secrets and safety"),
                ("testing", "Tests"),
                ("language-version", "Language version"),
                ("local", "Local rules"),
            ],
            "{body}"
        );
        assert!(standards.group("language-version").unwrap().supplied);
        assert_eq!(standards.warnings, [], "{body}");
    }
}

#[test]
fn an_indexed_group_given_another_title_warns_and_keeps_the_index_title_and_a_local_group_keeps_its_own()
 {
    let map = map_binding("example-standards/adoption/v1", &[]);
    let standards = read_adopting(
        &map,
        "[[group]]\nname = \"language-version\"\ntitle = \"Pinned versions\"\n",
    );
    assert_eq!(
        standards.group("language-version").unwrap().title,
        "Language version"
    );
    let warnings: Vec<(&str, Option<usize>)> = standards
        .warnings
        .iter()
        .map(|warning| (warning.code.as_str(), warning.line))
        .collect();
    assert_eq!(warnings, [("trew::standards::group_title", Some(8))]);
    let local = read_adopting(
        &map,
        "[[group]]\nname = \"scan\"\ntitle = \"Secret scan\"\n",
    );
    assert_eq!(local.group("scan").unwrap().title, "Secret scan");
    assert_eq!(local.warnings, []);
}

#[test]
fn a_map_without_an_index_is_read_under_its_standard_only_and_warns_index_absent() {
    let standards = read_files(&[
        (
            "standards.toml",
            &format!("{HEAD}[[adopt]]\nfile = \"r.toml\"\n"),
        ),
        (
            "r.toml",
            &map_binding("example-standards/adoption/v1", &["BASE-58"]),
        ),
    ])
    .unwrap();
    let rule = standards.rule("example-standards/BASE-58").unwrap();
    assert_eq!(rule.concern, None);
    assert!(rule.pins.is_empty());
    let warnings: Vec<(&str, Option<usize>)> = standards
        .warnings
        .iter()
        .map(|warning| (warning.code.as_str(), warning.line))
        .collect();
    assert_eq!(warnings, [("trew::standards::index_absent", Some(4))]);
    let indexed = read_adopting(
        &map_binding("example-standards/adoption/v1", &["BASE-58"]),
        "",
    );
    assert_eq!(
        indexed
            .rule("example-standards/BASE-58")
            .unwrap()
            .concern
            .as_deref(),
        Some("language-version")
    );
    assert_eq!(indexed.warnings, []);
}

#[test]
fn a_standard_named_as_a_concern_group_of_an_index_is_refused_and_its_twin_is_read() {
    let other = INDEX.replace("example-standards", "testing");
    let refused = read_files(&[
        (
            "standards.toml",
            &format!(
                "{HEAD}[[adopt]]\nfile = \"r.toml\"\nindex = \"r-index.toml\"\n[[adopt]]\nfile = \"t.toml\"\nindex = \"t-index.toml\"\n"
            ),
        ),
        ("r.toml", &map_binding("example-standards/adoption/v1", &["BASE-3"])),
        ("r-index.toml", INDEX),
        ("t.toml", &map_binding("testing/adoption/v1", &["BASE-3"])),
        ("t-index.toml", &other),
    ])
    .unwrap_err();
    assert_eq!(refused.code.as_str(), "trew::standards::adopted_invalid");
    read_adopting(
        &map_binding("example-standards/adoption/v1", &["BASE-3"]),
        "",
    );
}

#[test]
fn a_group_pin_declares_a_rule_of_the_group_with_its_pins_and_a_malformed_pin_is_refused() {
    let pin = "[[group.pin]]\nrule = \"tool-version\"\nfile = \"tool.toml\"\nkey = \"tool.channel\"\nrelease = \"x.y.z\"\n";
    let standards = read_body(&format!("[[group]]\nname = \"versions\"\n{pin}")).unwrap();
    let rule = standards.rule("versions/tool-version").unwrap();
    assert_eq!(rule.pins.len(), 1);
    assert_eq!(rule.text, "tool.toml's tool.channel is a release x.y.z.");
    assert!(standards.group("versions").unwrap().supplied);
    let malformed = pin.replace("x.y.z", "x");
    assert_eq!(
        refusal(&format!("[[group]]\nname = \"versions\"\n{malformed}")).0,
        "trew::standards::invalid"
    );
    assert_eq!(
        refusal(&format!("[[group]]\nname = \"versions\"\n{pin}{pin}")).0,
        "trew::standards::invalid"
    );
}

#[test]
fn a_local_rule_has_no_concern_group() {
    let standards = read_body(README).unwrap();
    assert_eq!(standards.rule("local/readme").unwrap().concern, None);
    assert_eq!(standards.warnings, []);
}

/// The head of a `trew/standards/v3` standards.toml.
const HEAD_V3: &str =
    "schema = \"trew/standards/v3\"\nrepository = \"acme/widgets\"\nset = \"acme/standards\"\n";

/// A `[[group]]` and a `[[suite]]` `gates` of the case `lane`.
const GATES: &str = "[[group]]\nname = \"testing\"\n\n[[suite]]\nname = \"gates\"\ngroups = [\"testing\"]\ncases = [\"lane\"]\n";

/// Reads a `trew/standards/v3` standards.toml of `HEAD_V3`, `README`,
/// `GATES` and `jobs`.
fn read_jobs(jobs: &str) -> Result<Standards, StandardsError> {
    read_files(&[(
        "standards.toml",
        &format!("{HEAD_V3}{README}\n{GATES}\n{jobs}"),
    )])
}

/// Returns the code of the error that reading `jobs` gives.
fn job_refusal(jobs: &str) -> String {
    read_jobs(jobs).unwrap_err().code.as_str().to_owned()
}

/// A `[[job]]` `lane` that judges the rule `local/readme` and the case
/// `gates/lane`.
const LANE_JOB: &str = "[[job]]\nname = \"lane\"\njudges = [\"local/readme\", \"gates/lane\"]\n";

#[test]
fn a_job_is_read_with_the_rules_and_cases_it_judges() {
    let standards = read_jobs(LANE_JOB).unwrap();
    assert_eq!(
        standards.jobs,
        [crate::Job::new(
            "lane",
            vec!["local/readme".to_owned(), "gates/lane".to_owned()]
        )]
    );
}

#[test]
fn a_rule_two_jobs_judge_is_read_and_a_job_may_judge_nothing() {
    let second = "[[job]]\nname = \"app\"\njudges = [\"local/readme\"]\n\n[[job]]\nname = \"setup\"\njudges = []\n";
    let standards = read_jobs(&format!("{LANE_JOB}\n{second}")).unwrap();
    let names: Vec<&str> = standards.jobs.iter().map(|job| job.name.as_str()).collect();
    assert_eq!(names, ["lane", "app", "setup"]);
}

#[test]
fn a_job_in_a_v2_or_v1_file_is_refused_and_both_still_read_without_one() {
    for schema in ["trew/standards/v2", "trew/standards/v1"] {
        let head = HEAD_V3.replace("trew/standards/v3", schema);
        let without = format!("{head}{README}\n{GATES}");
        assert!(
            read_files(&[("standards.toml", &without)]).is_ok(),
            "{schema}"
        );
        let error =
            read_files(&[("standards.toml", &format!("{without}\n{LANE_JOB}"))]).unwrap_err();
        assert_eq!(error.code.as_str(), "trew::standards::invalid", "{schema}");
        assert!(
            error.message.contains("trew/standards/v3"),
            "{}",
            error.message
        );
    }
}

#[test]
fn a_job_that_judges_an_undeclared_rule_or_case_is_refused_as_unknown_rule() {
    for id in ["local/missing", "gates/macos", "other/lane", "lane"] {
        let job = format!("[[job]]\nname = \"lane\"\njudges = [\"{id}\"]\n");
        assert_eq!(job_refusal(&job), "trew::standards::unknown_rule", "{id}");
    }
}

#[test]
fn a_job_that_judges_a_rule_trew_judges_itself_is_refused() {
    let pinned = format!(
        "{HEAD_V3}[[group]]\nname = \"language-version\"\n\n[[group.pin]]\nrule = \"tool-version\"\nfile = \"tool.toml\"\nkey = \"tool.channel\"\nrelease = \"x.y.z\"\n\n[[job]]\nname = \"lane\"\njudges = [\"language-version/tool-version\"]\n"
    );
    let error = read_files(&[
        ("standards.toml", &pinned),
        ("tool.toml", "[tool]\nchannel = \"1.2.3\"\n"),
    ])
    .unwrap_err();
    assert_eq!(error.code.as_str(), "trew::standards::invalid");
    assert!(error.message.contains("version pin"), "{}", error.message);
}

#[test]
fn a_job_name_given_twice_is_refused_as_duplicate_id() {
    assert_eq!(
        job_refusal(&format!("{LANE_JOB}\n{LANE_JOB}")),
        "trew::standards::duplicate_id"
    );
}

#[test]
fn a_job_that_lists_an_id_twice_or_has_a_name_github_refuses_is_invalid() {
    for job in [
        "[[job]]\nname = \"lane\"\njudges = [\"gates/lane\", \"gates/lane\"]\n",
        "[[job]]\nname = \"1lane\"\njudges = []\n",
        "[[job]]\nname = \"lane job\"\njudges = []\n",
        "[[job]]\nname = \"\"\njudges = []\n",
        "[[job]]\nname = \"lane\"\n",
    ] {
        assert_eq!(job_refusal(job), "trew::standards::invalid", "{job}");
    }
    assert!(read_jobs("[[job]]\nname = \"_lane-2\"\njudges = []\n").is_ok());
}

#[test]
fn the_starter_is_a_trew_standards_v3_file_that_reads() {
    assert!(
        super::STARTER.starts_with("schema = \"trew/standards/v3\"\n"),
        "{}",
        super::STARTER
    );
    let standards = read_files(&[("standards.toml", super::STARTER)]).unwrap();
    assert!(standards.rule("local/readme").is_some());
    assert_eq!(standards.warnings, []);
}

#[test]
fn the_starter_takes_a_job_that_judges_its_rule_and_its_v2_twin_refuses_one() {
    let job = "\n[[job]]\nname = \"lane\"\njudges = [\"local/readme\"]\n";
    let with_job = format!("{}{job}", super::STARTER);
    let standards = read_files(&[("standards.toml", &with_job)]).unwrap();
    assert_eq!(standards.jobs.len(), 1);
    let v2 = with_job.replace("trew/standards/v3", "trew/standards/v2");
    let error = read_files(&[("standards.toml", &v2)]).unwrap_err();
    assert_eq!(error.code.as_str(), "trew::standards::invalid");
}
