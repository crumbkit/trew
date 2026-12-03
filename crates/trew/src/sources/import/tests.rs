use super::CommandImport;
use crate::{Import, Outcome, RuleSource, SourceContext};

/// Runs an import whose command is `command` in a new empty directory.
fn collect(command: &str) -> Result<Vec<crate::SourcedRule>, crate::ExtensionError> {
    let dir = tempfile::tempdir().unwrap();
    let mut import = Import::new("scanner", "command");
    import.params.insert("command".to_owned(), command.into());
    CommandImport.collect(&import, &SourceContext::new(dir.path()))
}

/// Returns a command that prints `json`.
fn printing(json: &str) -> String {
    format!("cat <<'JSON'\n{json}\nJSON")
}

#[test]
fn an_import_with_valid_results_supplies_its_rules() {
    let rules = collect(&printing(
        r#"{"schema":"trew/results/v1","rules":[
            {"id":"a","text":"A holds.","result":"pass"},
            {"id":"b","text":"B holds.","result":"fail","output":"b broke"},
            {"id":"c","text":"C holds.","result":"not_run","code":"scan::rules::skipped","message":"no data"},
            {"id":"d","text":"D holds.","result":"stale"}]}"#,
    ))
    .unwrap();
    let outcomes: Vec<&Outcome> = rules.iter().map(|rule| &rule.outcome).collect();
    assert_eq!(rules.len(), 4);
    assert_eq!(outcomes.first(), Some(&&Outcome::Pass));
    assert_eq!(
        outcomes.get(1),
        Some(&&Outcome::Fail {
            output: "b broke".to_owned()
        })
    );
    assert!(
        matches!(outcomes.get(2), Some(Outcome::NotRun { code, .. }) if code.as_str() == "scan::rules::skipped")
    );
}

#[test]
fn an_import_that_prints_invalid_json_is_refused() {
    let error = collect("echo 'not json'").unwrap_err();
    assert_eq!(error.code.as_str(), "trew::imports::invalid");
}

#[test]
fn an_import_with_another_schema_is_refused() {
    let error = collect(&printing(r#"{"schema":"other/v1","rules":[]}"#)).unwrap_err();
    assert_eq!(error.code.as_str(), "trew::imports::invalid");
}

#[test]
fn an_import_that_names_an_id_twice_is_refused_and_its_twin_with_two_ids_is_read() {
    let twice = r#"{"schema":"trew/results/v1","rules":[
        {"id":"a","text":"A.","result":"pass"},{"id":"a","text":"A.","result":"fail"}]}"#;
    let error = collect(&printing(twice)).unwrap_err();
    assert_eq!(error.code.as_str(), "trew::imports::duplicate_id");
    let distinct = r#"{"schema":"trew/results/v1","rules":[
        {"id":"a","text":"A.","result":"pass"},{"id":"b","text":"B.","result":"fail"}]}"#;
    assert_eq!(collect(&printing(distinct)).unwrap().len(), 2);
}

#[test]
fn an_import_whose_command_exits_with_another_code_is_refused_and_names_its_error() {
    let error = collect("echo broken >&2; exit 4").unwrap_err();
    assert_eq!(error.code.as_str(), "trew::imports::failed");
    assert!(error.message.contains("exited with 4: broken"), "{error}");
}

#[test]
fn validate_refuses_an_import_without_a_command_and_admits_one_with_it() {
    assert!(CommandImport.validate(&toml::Table::new()).is_err());
    let mut params = toml::Table::new();
    params.insert("command".to_owned(), "./scan".into());
    assert!(CommandImport.validate(&params).is_ok());
    params.insert("flag".to_owned(), true.into());
    assert!(CommandImport.validate(&params).is_err());
}
