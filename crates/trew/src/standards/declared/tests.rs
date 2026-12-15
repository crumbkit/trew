//! standards.toml's `[[opt_out]]` and `[[not_applicable]]`, and the rules
//! of a `trew/index/v3` index that no binding measures.

use crate::standards::{Standards, StandardsError, read};
use crate::{Declaration, DeclaredBy, Stance, Unbound};

/// The head of a standards.toml that may declare.
const HEAD: &str =
    "schema = \"trew/standards/v2\"\nrepository = \"acme/widgets\"\nset = \"acme/standards\"\n";

/// The adoption of example-standards with its index, on lines 4 to 6.
const ADOPT: &str = "[[adopt]]\nfile = \"r.toml\"\nindex = \"r-index.toml\"\n";

/// A version 3 index of example-standards: BASE-3 and BASE-7 in the
/// profile `base`, SVC-1 in `service` and LIB-4 in `library`.
const INDEX: &str = "schema = \"trew/index/v3\"\nstandard = \"example-standards\"\nsource = \"acme/example-standards\"\ncommit = \"3ecc7f5764b4cb3b0be4a3327b21512e0a1c1361\"\ngroups_commit = \"6d822f58355cab131b73bda9e203ab07e2214675\"\n\n[groups]\n\"interface\" = \"Interfaces and compatibility\"\n\"security\" = \"Secrets and safety\"\n\"testing\" = \"Tests\"\n\n[rules]\n\"BASE-3\" = { group = \"security\", profile = \"base\" }\n\"BASE-7\" = { group = \"testing\", profile = \"base\" }\n\"LIB-4\" = { group = \"interface\", profile = \"library\" }\n\"SVC-1\" = { group = \"interface\", profile = \"service\" }\n";

/// A map that adopts the profiles `base` and `library` and binds BASE-3.
const MAP: &str = "schema = \"example-standards/adoption/v1\"\nprofiles = [\"base\", \"library\"]\n[[binding]]\nrule = \"BASE-3\"\n";

/// Reads a standards.toml of `head`, [`ADOPT`] and `body`, beside `map`
/// and `index`.
fn read_with(head: &str, body: &str, map: &str, index: &str) -> Result<Standards, StandardsError> {
    let dir = tempfile::tempdir().unwrap();
    for (path, text) in [
        ("standards.toml", format!("{head}{ADOPT}{body}")),
        ("r.toml", map.to_owned()),
        ("r-index.toml", index.to_owned()),
    ] {
        #[expect(
            clippy::disallowed_methods,
            reason = "the test writes its fixture files"
        )]
        std::fs::write(dir.path().join(path), text).unwrap();
    }
    read(dir.path())
}

/// Reads [`HEAD`], [`ADOPT`] and `body` with [`MAP`] and [`INDEX`].
fn read_body(body: &str) -> Result<Standards, StandardsError> {
    read_with(HEAD, body, MAP, INDEX)
}

/// Returns the code and line of the refusal of `body`.
fn refusal(body: &str) -> (String, Option<usize>) {
    let error = read_body(body).unwrap_err();
    (error.code.as_str().to_owned(), error.line)
}

/// Returns an entry of `table` for `rule` with `reason` and `extra` lines.
fn entry(table: &str, rule: &str, reason: &str, extra: &str) -> String {
    format!("[[{table}]]\nrule = \"{rule}\"\nreason = \"{reason}\"\n{extra}")
}

/// Returns each unbound rule's name and stance.
fn stances(standards: &Standards) -> Vec<(String, Stance)> {
    standards
        .unbound
        .iter()
        .map(|rule| (rule.name(), rule.stance.clone()))
        .collect()
}

/// Returns a declaration of standards.toml with `reason` and `link`.
fn declared(reason: &str, link: Option<&str>) -> Declaration {
    Declaration {
        reason: reason.to_owned(),
        link: link.map(str::to_owned),
        by: DeclaredBy::StandardsToml,
    }
}

#[test]
fn every_rule_of_the_index_that_no_binding_measures_is_declared_not_applicable_by_profile_or_not_reported()
 {
    let body = format!(
        "{}{}",
        entry(
            "opt_out",
            "example-standards/BASE-7",
            "The tool has no tests of its own.",
            "link = \"https://github.com/acme/widgets/issues/7\"\n"
        ),
        entry(
            "not_applicable",
            "example-standards/LIB-4",
            "The crate publishes no library.",
            ""
        ),
    );
    let standards = read_body(&body).unwrap();
    assert_eq!(
        stances(&standards),
        [
            (
                "example-standards/BASE-7".to_owned(),
                Stance::OptedOut(declared(
                    "The tool has no tests of its own.",
                    Some("https://github.com/acme/widgets/issues/7")
                ))
            ),
            (
                "example-standards/LIB-4".to_owned(),
                Stance::NotApplicable(declared("The crate publishes no library.", None))
            ),
            (
                "example-standards/SVC-1".to_owned(),
                Stance::NotApplicable(Declaration {
                    reason: "The map adopts no service profile.".to_owned(),
                    link: None,
                    by: DeclaredBy::Profile,
                })
            ),
        ]
    );
    assert_eq!(
        standards
            .unbound
            .first()
            .map(|rule| rule.concern.as_deref()),
        Some(Some("testing"))
    );
    let undeclared = read_body("").unwrap();
    let names: Vec<(String, Stance)> = stances(&undeclared);
    assert_eq!(
        names[0],
        ("example-standards/BASE-7".to_owned(), Stance::NotReported)
    );
    assert_eq!(
        names[1],
        ("example-standards/LIB-4".to_owned(), Stance::NotReported)
    );
    assert_eq!(names.len(), 3);
    assert_eq!(undeclared.warnings, []);
}

#[test]
fn a_map_without_profiles_adopts_every_rule_of_its_index() {
    let map = MAP.replace("profiles = [\"base\", \"library\"]\n", "");
    let standards = read_with(HEAD, "", &map, INDEX).unwrap();
    let names: Vec<(String, Stance)> = stances(&standards);
    assert_eq!(
        names,
        [
            ("example-standards/BASE-7".to_owned(), Stance::NotReported),
            ("example-standards/LIB-4".to_owned(), Stance::NotReported),
            ("example-standards/SVC-1".to_owned(), Stance::NotReported),
        ]
    );
}

#[test]
fn a_concern_group_that_only_an_unbound_rule_names_is_listed_and_a_standard_with_no_binding_is_a_group()
 {
    let map = MAP.replace("[[binding]]\nrule = \"BASE-3\"\n", "");
    let standards = read_with(HEAD, "", &map, INDEX).unwrap();
    let groups: Vec<&str> = standards
        .groups
        .iter()
        .map(|group| group.name.as_str())
        .collect();
    assert_eq!(
        groups,
        [
            "example-standards",
            "security",
            "testing",
            "interface",
            "local"
        ]
    );
}

/// [`INDEX`] as a `trew/index/v2` index, whose rules name no profile.
fn index_v2() -> String {
    INDEX
        .replace("trew/index/v3", "trew/index/v2")
        .replace(
            "{ group = \"security\", profile = \"base\" }",
            "\"security\"",
        )
        .replace("{ group = \"testing\", profile = \"base\" }", "\"testing\"")
        .replace(
            "{ group = \"interface\", profile = \"library\" }",
            "\"interface\"",
        )
        .replace(
            "{ group = \"interface\", profile = \"service\" }",
            "\"interface\"",
        )
}

#[test]
fn a_version_2_index_warns_index_v2_and_gives_only_the_declared_rules_and_its_v3_twin_gives_every_rule()
 {
    let body = entry("opt_out", "example-standards/SVC-1", "No service.", "");
    let standards = read_with(HEAD, &body, MAP, &index_v2()).unwrap();
    assert_eq!(
        stances(&standards),
        [(
            "example-standards/SVC-1".to_owned(),
            Stance::OptedOut(declared("No service.", None))
        )]
    );
    let warnings: Vec<(&str, Option<usize>)> = standards
        .warnings
        .iter()
        .map(|warning| (warning.code.as_str(), warning.line))
        .collect();
    assert_eq!(warnings, [("trew::standards::index_v2", Some(4))]);
    assert!(
        standards.warnings[0].message.contains("r-index.toml"),
        "{}",
        standards.warnings[0].message
    );
    assert_eq!(read_body("").unwrap().unbound.len(), 3);
}

#[test]
fn a_rule_outside_the_adopted_profiles_is_refused_as_unknown_rule_and_its_twin_in_one_is_read() {
    for rule in [
        "example-standards/SVC-1",
        "example-standards/BASE-99",
        "other-standards/BASE-7",
        "local/readme",
        "BASE-7",
    ] {
        let body = entry("opt_out", rule, "Why.", "");
        assert_eq!(
            refusal(&body),
            ("trew::standards::unknown_rule".to_owned(), Some(7)),
            "{rule}"
        );
    }
    assert!(read_body(&entry("opt_out", "example-standards/BASE-7", "Why.", "")).is_ok());
}

#[test]
fn a_blank_or_long_reason_or_a_link_that_is_not_https_is_refused_as_invalid_and_its_twin_is_read() {
    let rule = "example-standards/BASE-7";
    let long = "x".repeat(1001);
    for bad in [
        entry("not_applicable", rule, " ", ""),
        entry("not_applicable", rule, "", ""),
        entry("not_applicable", rule, &long, ""),
        entry(
            "not_applicable",
            rule,
            "Why.",
            "link = \"http://example.com/1\"\n",
        ),
        entry("not_applicable", rule, "Why.", "link = \"https://\"\n"),
        entry("not_applicable", rule, "Why.", "link = \"https://a b\"\n"),
    ] {
        assert_eq!(
            refusal(&bad),
            ("trew::standards::invalid".to_owned(), Some(7)),
            "{bad}"
        );
    }
    let longest = "x".repeat(1000);
    assert!(
        read_body(&entry(
            "not_applicable",
            rule,
            &longest,
            "link = \"https://example.com/1\"\n"
        ))
        .is_ok()
    );
}

#[test]
fn a_bound_rule_that_is_declared_or_a_rule_declared_twice_is_refused_as_declared_twice() {
    let bound = entry("opt_out", "example-standards/BASE-3", "Why.", "");
    assert_eq!(
        refusal(&bound),
        ("trew::standards::declared_twice".to_owned(), Some(7))
    );
    let once = entry("opt_out", "example-standards/BASE-7", "Why.", "");
    let twice = format!(
        "{once}{}",
        entry("not_applicable", "example-standards/BASE-7", "Why.", "")
    );
    assert_eq!(
        refusal(&twice),
        ("trew::standards::declared_twice".to_owned(), Some(10))
    );
    assert_eq!(
        refusal(&format!("{once}{once}")),
        ("trew::standards::declared_twice".to_owned(), Some(10))
    );
    assert!(read_body(&once).is_ok());
}

#[test]
fn a_version_1_file_that_declares_is_refused_and_its_version_1_twin_without_declarations_is_read() {
    let v1 = HEAD.replace("trew/standards/v2", "trew/standards/v1");
    let body = entry("opt_out", "example-standards/BASE-7", "Why.", "");
    let error = read_with(&v1, &body, MAP, INDEX).unwrap_err();
    assert_eq!(
        (error.code.as_str(), error.line),
        ("trew::standards::invalid", Some(7))
    );
    assert!(
        error.message.contains("trew/standards/v2"),
        "{}",
        error.message
    );
    let read = read_with(&v1, "", MAP, INDEX).unwrap();
    assert_eq!(read.unbound.len(), 3);
}

#[test]
fn an_unbound_rule_names_its_standard_and_concern_group() {
    let standards = read_body("").unwrap();
    let rule: &Unbound = standards.unbound.first().unwrap();
    assert_eq!(
        (
            rule.group.as_str(),
            rule.id.as_str(),
            rule.concern.as_deref()
        ),
        ("example-standards", "BASE-7", Some("testing"))
    );
}
