use jiff::civil::date;

use super::{RunOptions, run};
use crate::{
    Check, CheckContext, CheckKind, Code, Declarations, ExtensionError, Group, Import, Outcome,
    Registry, Rule,
};

/// A check kind whose every run fails with `team::checks::broken`.
struct Broken;

impl CheckKind for Broken {
    fn name(&self) -> &str {
        "broken"
    }

    fn run(
        &self,
        _check: &Check,
        _rule: &Rule,
        _context: &CheckContext<'_>,
    ) -> Result<Outcome, ExtensionError> {
        Err(ExtensionError::new(
            Code::new("team::checks::broken").unwrap(),
            "the check broke",
        ))
    }
}

/// Returns declarations of `rules` and `imports`, in the local group and
/// the imports' groups.
fn declarations(rules: Vec<Rule>, imports: Vec<Import>) -> Declarations {
    let mut groups: Vec<Group> = imports
        .iter()
        .map(|import| Group::new(import.name.clone(), import.name.clone()))
        .collect();
    groups.push(Group::new("local", "Local rules"));
    Declarations {
        repository: "acme/widgets".to_owned(),
        set: "acme/standards".to_owned(),
        rules,
        imports,
        groups,
    }
}

/// Runs `declarations` with `registry` in a new empty directory.
fn run_in(declarations: &Declarations, registry: &Registry, only: Option<&str>) -> crate::Results {
    let dir = tempfile::tempdir().unwrap();
    let mut options = RunOptions::new(dir.path(), date(2026, 12, 3));
    options.only = only;
    run(declarations, registry, &options)
}

#[test]
fn a_check_kind_that_returns_an_error_makes_its_rule_unreadable_and_the_others_still_run() {
    let registry = Registry::builtin().check(Broken);
    let declarations = declarations(
        vec![
            Rule::new("local", "a", "A").check(Check::new("broken")),
            Rule::new("local", "b", "B").check(Check::command("true")),
        ],
        Vec::new(),
    );
    let results = run_in(&declarations, &registry, None);
    let outcomes: Vec<&Outcome> = results.rules.iter().map(|rule| &rule.outcome).collect();
    assert!(
        matches!(outcomes.first(), Some(Outcome::NotRun { code, .. }) if code.as_str() == "team::checks::broken")
    );
    assert_eq!(outcomes.get(1), Some(&&Outcome::Pass));
}

#[test]
fn a_rule_with_a_failing_and_a_passing_check_fails() {
    let declarations = declarations(
        vec![
            Rule::new("local", "a", "A")
                .check(Check::command("true"))
                .check(Check::command("false")),
        ],
        Vec::new(),
    );
    let results = run_in(&declarations, &Registry::builtin(), None);
    assert!(matches!(
        results.rules.first().map(|rule| &rule.outcome),
        Some(Outcome::Fail { .. })
    ));
    assert_eq!(
        results.rules.first().unwrap().checks,
        ["true".to_owned(), "false".to_owned()]
    );
}

#[test]
fn a_failed_import_is_refused_with_its_rules_absent_and_the_rules_still_run() {
    let mut import = Import::new("scan", "command");
    import.params.insert("command".to_owned(), "exit 3".into());
    let declarations = declarations(
        vec![Rule::new("local", "a", "A").check(Check::command("true"))],
        vec![import],
    );
    let results = run_in(&declarations, &Registry::builtin(), None);
    assert_eq!(results.rules.len(), 1);
    let refusal = results.refused.first().unwrap();
    assert_eq!(refusal.import, "scan");
    assert_eq!(refusal.code.as_str(), "trew::imports::failed");
}

#[test]
fn only_runs_the_named_rule() {
    let declarations = declarations(
        vec![
            Rule::new("local", "a", "A").check(Check::command("false")),
            Rule::new("local", "b", "B").check(Check::command("true")),
        ],
        Vec::new(),
    );
    let results = run_in(&declarations, &Registry::builtin(), Some("local/b"));
    let names: Vec<String> = results.rules.iter().map(crate::RuleResult::name).collect();
    assert_eq!(names, ["local/b"]);
}

#[test]
fn rules_come_in_group_order_then_id_order() {
    let mut import = Import::new("scan", "command");
    import.params.insert(
        "command".to_owned(),
        "echo '{\"schema\":\"trew/results/v1\",\"rules\":[{\"id\":\"z\",\"text\":\"Z\",\"result\":\"pass\"}]}'".into(),
    );
    let declarations = declarations(
        vec![
            Rule::new("local", "b", "B").check(Check::command("true")),
            Rule::new("local", "a", "A").check(Check::command("true")),
        ],
        vec![import],
    );
    let results = run_in(&declarations, &Registry::builtin(), None);
    let names: Vec<String> = results.rules.iter().map(crate::RuleResult::name).collect();
    assert_eq!(names, ["scan/z", "local/a", "local/b"]);
}
