use std::collections::BTreeSet;

use super::record::{self, record_faults};
use super::uses::{Node, Reference, Uses, expressions, parse, references};
use super::{CheckKind, Secrets, SecretsEntry};

/// Returns the names that `references` finds in `expression`, and the
/// quoted hiding uses.
fn found(expression: &str) -> (Vec<String>, Vec<String>) {
    let mut named = Vec::new();
    let mut hidden = Vec::new();
    for reference in references(expression) {
        match reference {
            Reference::Named(name) => named.push(name),
            Reference::Hidden(quoted) => hidden.push(quoted),
        }
    }
    (named, hidden)
}

#[test]
fn a_property_or_a_literal_index_names_a_secret() {
    assert_eq!(found(" secrets.EXAMPLE_TOKEN ").0, ["EXAMPLE_TOKEN"]);
    assert_eq!(found("secrets . EXAMPLE_TOKEN").0, ["EXAMPLE_TOKEN"]);
    assert_eq!(found("Secrets.example_token").0, ["example_token"]);
    assert_eq!(found("secrets['EXAMPLE_TOKEN']").0, ["EXAMPLE_TOKEN"]);
    assert_eq!(found("secrets[ 'EXAMPLE_TOKEN' ]").0, ["EXAMPLE_TOKEN"]);
    assert_eq!(
        found("secrets.A_TOKEN || secrets.B_TOKEN").0,
        ["A_TOKEN", "B_TOKEN"]
    );
}

#[test]
fn a_mention_that_hides_its_names_is_quoted_and_its_named_twin_is_not() {
    for (expression, quoted) in [
        (" toJSON(secrets) ", "toJSON(secrets)"),
        ("toJSON( secrets )", "toJSON( secrets )"),
        (
            "secrets[format('{0}_TOKEN', matrix.name)]",
            "secrets[format('{0}_TOKEN', matrix.name)]",
        ),
        ("secrets[matrix.name]", "secrets[matrix.name]"),
        ("secrets.*", "secrets.*"),
        ("secrets", "secrets"),
        ("contains(secrets, 'x') && true", "contains(secrets, 'x')"),
    ] {
        let (named, hidden) = found(expression);
        assert!(named.is_empty(), "{expression}: {named:?}");
        assert_eq!(hidden, [quoted], "{expression}");
    }
    assert_eq!(
        found("toJSON(secrets.EXAMPLE_TOKEN)").1,
        Vec::<String>::new()
    );
}

#[test]
fn a_literal_or_another_objects_property_is_not_the_secrets_context() {
    for expression in [
        "'secrets.EXAMPLE_TOKEN'",
        "'it''s secrets'",
        "github.event.secrets",
        "steps.read.outputs.secrets",
        "my-secrets.x",
        "toJSON(github.event)",
    ] {
        assert_eq!(found(expression), (Vec::new(), Vec::new()), "{expression}");
    }
}

#[test]
fn each_expression_of_a_string_is_found_and_a_brace_in_a_literal_does_not_end_one() {
    assert_eq!(
        expressions("a ${{ secrets.A }} b ${{ format('}}', secrets.B) }}"),
        [" secrets.A ", " format('}}', secrets.B) "]
    );
    assert_eq!(expressions("echo secrets.A"), Vec::<&str>::new());
    assert_eq!(expressions("${{ secrets.A"), [" secrets.A"]);
}

/// Returns what `yaml`, the text of `file`, uses.
fn uses_of(file: &str, yaml: &str) -> Uses {
    let mut uses = Uses::default();
    uses.add(file, &parse(yaml).unwrap());
    uses
}

#[test]
fn a_comment_is_not_a_use_and_an_if_is_one_whole_expression() {
    let uses = uses_of(
        "w.yml",
        "# ${{ secrets.OLD }}\non: push\njobs:\n  a:\n    if: secrets.A != ''\n    steps:\n      - run: echo hi # ${{ secrets.ALSO_OLD }}\n",
    );
    assert_eq!(uses.names.keys().collect::<Vec<_>>(), ["A"]);
    assert!(uses.hidden.is_empty());
}

#[test]
fn a_called_workflow_receives_its_declared_names_only_when_it_has_no_other_trigger() {
    let called = "on:\n  workflow_call:\n    secrets:\n      token:\n        required: true\njobs:\n  a:\n    steps:\n      - run: ${{ secrets.TOKEN }} ${{ secrets.OTHER }}\n";
    let uses = uses_of("called.yml", called);
    assert_eq!(uses.names.keys().collect::<Vec<_>>(), ["OTHER"]);
    let also = called.replace("on:\n", "on:\n  push:\n");
    let uses = uses_of("called.yml", &also);
    assert_eq!(uses.names.keys().collect::<Vec<_>>(), ["OTHER", "TOKEN"]);
}

#[test]
fn secrets_inherit_is_hidden_and_a_key_named_secrets_with_a_map_is_not() {
    let uses = uses_of(
        "w.yml",
        "jobs:\n  a:\n    uses: ./x.yml\n    secrets: inherit\n  b:\n    uses: ./x.yml\n    secrets:\n      T: ${{ secrets.A }}\n",
    );
    assert_eq!(uses.names.keys().collect::<Vec<_>>(), ["A"]);
    assert_eq!(
        uses.hidden,
        [
            "w.yml passes every secret to a reusable workflow with `secrets: inherit` at jobs.a.secrets; pass each secret by name"
        ]
    );
}

#[test]
fn a_yaml_key_named_on_stays_a_string() {
    let node = parse("on: push\n").unwrap();
    assert_eq!(
        node,
        Node::Map(vec![(
            Node::Text("on".to_owned()),
            Node::Text("push".to_owned())
        )])
    );
}

#[test]
fn yaml_with_a_key_given_twice_or_a_tab_indent_is_refused() {
    assert!(parse("on: push\non: push\n").is_err());
    assert!(parse("jobs:\n\ta: 1\n").is_err());
    assert!(parse("on: push\n").is_ok());
}

#[test]
fn a_records_check_takes_exempt_names_and_a_rotation_check_takes_none() {
    let entry = |check, exempt: Option<&[&str]>| SecretsEntry {
        rule: "R-1".to_owned(),
        check,
        exempt: exempt.map(|names| names.iter().map(|name| (*name).to_owned()).collect()),
    };
    assert!(Secrets::from_entry(&entry(CheckKind::Records, Some(&["GITHUB_TOKEN"]))).is_ok());
    assert!(Secrets::from_entry(&entry(CheckKind::Records, None)).is_ok());
    assert!(Secrets::from_entry(&entry(CheckKind::Rotation, None)).is_ok());
    assert!(
        Secrets::from_entry(&entry(CheckKind::Rotation, Some(&[])))
            .unwrap_err()
            .contains("only a records check")
    );
    assert!(
        Secrets::from_entry(&entry(CheckKind::Records, Some(&["1_TOKEN"])))
            .unwrap_err()
            .contains("1_TOKEN")
    );
}

#[test]
fn a_secret_name_is_letters_digits_and_underscores_not_starting_with_a_digit() {
    for name in ["EXAMPLE_TOKEN", "_X", "a1"] {
        assert!(record::is_name(name), "{name}");
    }
    for name in ["", "1X", "A-B", "A B", "A.B"] {
        assert!(!record::is_name(name), "{name}");
    }
}

#[test]
fn an_exempt_name_needs_no_record_and_its_twin_that_is_not_exempt_does() {
    let mut uses = Uses::default();
    uses.names
        .entry("GITHUB_TOKEN".to_owned())
        .or_default()
        .insert("w.yml".to_owned());
    let exempt: BTreeSet<String> = ["GITHUB_TOKEN".to_owned()].into();
    assert!(record_faults(None, &uses, &exempt, "acme/widgets").is_empty());
    assert_eq!(
        record_faults(None, &uses, &BTreeSet::new(), "acme/widgets"),
        [
            "secrets.toml does not exist; record each secret below in it",
            "GITHUB_TOKEN has no record in secrets.toml, and w.yml reads it"
        ]
    );
}

#[test]
fn a_records_file_without_a_schema_or_with_an_unknown_key_is_refused() {
    assert!(
        record::parse("[[secret]]\nname = \"A\"\n")
            .unwrap_err()
            .contains("has no `schema`")
    );
    let unknown =
        record::parse("schema = \"trew/secrets/v1\"\n[[secret]]\nname = \"A\"\nvalue = \"x\"\n")
            .unwrap_err();
    assert!(unknown.contains("at line 4"), "{unknown}");
    assert!(record::parse("schema = \"trew/secrets/v1\"\n").is_ok());
}
