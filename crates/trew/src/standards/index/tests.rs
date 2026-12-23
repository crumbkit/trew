use super::{Index, Lookup, is_commit, parse};

/// A valid index of `example-standards` with one rule and one pin.
const VALID: &str = "schema = \"trew/index/v3\"\nstandard = \"example-standards\"\nsource = \"acme/example-standards\"\ncommit = \"1111111111111111111111111111111111111111\"\ngroups_commit = \"2222222222222222222222222222222222222222\"\n\n[groups]\n\"language-version\" = \"Language version\"\n\n[rules]\n\"EX-1\" = { group = \"language-version\", profile = \"base\" }\n\n[[pin]]\nrule = \"EX-1\"\nfile = \"tool.toml\"\nkey = \"tool.channel\"\nrelease = \"x.y.z\"\n";

#[test]
fn a_valid_index_is_read_with_its_rules_titles_and_pins_and_looks_up_each_rule() {
    let index: Index = parse(VALID).unwrap();
    assert_eq!(index.standard, "example-standards");
    assert_eq!(index.source, "acme/example-standards");
    assert_eq!(index.groups["language-version"], "Language version");
    assert_eq!(index.pin.len(), 1);
    assert_eq!(
        index.lookup("EX-1"),
        Lookup::Group("language-version".to_owned())
    );
    assert_eq!(
        index.lookup("EX-2"),
        Lookup::Missing {
            commit: "1111111111111111111111111111111111111111".to_owned()
        }
    );
    let pins = index.pins_of("EX-1", std::path::Path::new("ui"));
    assert_eq!(pins.len(), 1);
    assert_eq!(pins[0].file(), std::path::Path::new("ui/tool.toml"));
    assert!(index.pins_of("EX-2", std::path::Path::new("")).is_empty());
}

#[test]
fn an_index_without_a_schema_is_refused_as_version_1_and_its_twin_with_one_is_read() {
    let v1 = VALID.replace("schema = \"trew/index/v3\"\n", "");
    assert!(parse(&v1).unwrap_err().contains("trew/index/v1"));
    let other = VALID.replace("trew/index/v3", "trew/index/v6");
    assert!(parse(&other).unwrap_err().contains("trew/index/v6"));
    assert!(parse(VALID).is_ok());
}

#[test]
fn an_unknown_key_is_refused_and_its_twin_without_it_is_read() {
    let unknown = VALID.replace("[groups]", "colour = \"red\"\n[groups]");
    assert!(parse(&unknown).unwrap_err().contains("colour"));
    assert!(parse(VALID).is_ok());
}

#[test]
fn a_missing_source_is_refused_and_its_twin_with_one_is_read() {
    let missing = VALID.replace("source = \"acme/example-standards\"\n", "");
    assert!(parse(&missing).unwrap_err().contains("source"));
    assert!(parse(VALID).is_ok());
}

#[test]
fn a_short_or_uppercase_commit_is_refused_and_its_twin_of_40_lowercase_digits_is_read() {
    let short = VALID.replace("1111111111111111111111111111111111111111", "1111");
    assert!(parse(&short).unwrap_err().contains("`commit`"));
    let upper = VALID.replace(
        "2222222222222222222222222222222222222222",
        "ABCDEF2222222222222222222222222222222222",
    );
    assert!(parse(&upper).unwrap_err().contains("`groups_commit`"));
    assert!(is_commit("2222222222222222222222222222222222222222"));
    assert!(parse(VALID).is_ok());
}

#[test]
fn a_rule_or_group_id_that_is_not_a_word_is_refused_and_its_word_twin_is_read() {
    for bad in [
        VALID.replace("\"EX-1\" =", "\"EX 1\" ="),
        VALID.replace("profile = \"base\"", "profile = \"base profile\""),
        VALID.replace("\"language-version\"", "\"language version\""),
        VALID.replace("\"example-standards\"\nsource", "\"-example\"\nsource"),
    ] {
        assert!(parse(&bad).is_err(), "{bad}");
    }
    assert!(parse(VALID).is_ok());
}

#[test]
fn a_group_without_a_title_or_named_local_is_refused_and_its_titled_twin_is_read() {
    for bad in [
        VALID.replace("\"language-version\" = \"Language version\"\n", ""),
        VALID.replace("\"Language version\"", "\" \""),
        VALID
            .replace(
                "\"language-version\" = \"Language",
                "\"local\" = \"Language",
            )
            .replace("= \"language-version\"", "= \"local\""),
    ] {
        assert!(parse(&bad).is_err(), "{bad}");
    }
    assert!(parse(VALID).is_ok());
}

#[test]
fn a_pin_of_a_rule_the_index_lacks_or_given_twice_is_refused_and_its_twin_is_read() {
    let unknown = VALID.replace("rule = \"EX-1\"", "rule = \"EX-2\"");
    assert!(parse(&unknown).unwrap_err().contains("EX-2"));
    let pin = &VALID[VALID.find("[[pin]]").unwrap()..];
    let twice = format!("{VALID}{pin}");
    assert!(parse(&twice).unwrap_err().contains("two pins"));
    let malformed = VALID.replace("release = \"x.y.z\"", "release = \"x\"");
    assert!(parse(&malformed).is_err());
    assert!(parse(VALID).is_ok());
}

#[test]
fn text_that_is_not_toml_is_refused() {
    assert!(
        parse("standard = \"x\n")
            .unwrap_err()
            .starts_with("it is not an index")
    );
}

#[test]
fn a_limit_of_an_index_is_read_under_its_folder_and_a_malformed_one_is_refused() {
    let limit = "[[limit]]\nrule = \"EX-2\"\nfiles = \"NOTES.md\"\nmax_words = 200\n";
    let with = |limits: &str| {
        VALID.replace(
            "[rules]\n",
            "[rules]\n\"EX-2\" = { group = \"language-version\", profile = \"base\" }\n",
        ) + limits
    };
    let index = parse(&with(limit)).unwrap();
    let read = index.limit_of("EX-2", std::path::Path::new("ui")).unwrap();
    assert_eq!(
        (read.rule(), read.files(), read.max_words()),
        ("EX-2", "NOTES.md", 200)
    );
    assert!(index.limit_of("EX-1", std::path::Path::new("")).is_none());
    for (bad, says) in [
        (limit.replace("EX-2", "EX-1"), "both a pin and a limit"),
        (limit.replace("EX-2", "EX-3"), "EX-3"),
        (format!("{limit}{limit}"), "two limits"),
        (limit.replace("200", "0"), "above 0"),
        (limit.replace("200", "-1"), "not an index"),
    ] {
        let refused = parse(&with(&bad)).unwrap_err();
        assert!(refused.contains(says), "{says}: {refused}");
    }
}

/// [`VALID`] as a `trew/index/v2` index, whose rules name no profile.
fn version_2() -> String {
    VALID.replace("trew/index/v3", "trew/index/v2").replace(
        "{ group = \"language-version\", profile = \"base\" }",
        "\"language-version\"",
    )
}

#[test]
fn a_version_3_index_gives_each_rule_its_profile_and_a_version_2_twin_gives_none() {
    let index = parse(VALID).unwrap();
    assert!(!index.v2);
    assert_eq!(index.rules["EX-1"].profile.as_deref(), Some("base"));
    let older = parse(&version_2()).unwrap();
    assert!(older.v2);
    assert_eq!(older.rules["EX-1"].group, "language-version");
    assert_eq!(older.rules["EX-1"].profile, None);
    assert_eq!(older.lookup("EX-1"), index.lookup("EX-1"));
}

#[test]
fn a_version_3_rule_without_a_profile_or_a_version_2_rule_with_one_is_refused() {
    let without = VALID.replace(", profile = \"base\"", "");
    assert!(parse(&without).unwrap_err().contains("profile"));
    let mixed = version_2().replace(
        "\"EX-1\" = \"language-version\"",
        "\"EX-1\" = { group = \"language-version\", profile = \"base\" }",
    );
    assert!(parse(&mixed).unwrap_err().starts_with("it is not an index"));
    assert!(parse(&version_2()).is_ok());
}

/// [`VALID`] as version 4, with R-2 to R-4 checked against two ecosystems.
fn with_dependabot(checks: &str, ecosystems: &str) -> String {
    let rules = "\"R-2\" = { group = \"language-version\", profile = \"repo\" }\n\"R-3\" = { group = \"language-version\", profile = \"repo\" }\n\"R-4\" = { group = \"language-version\", profile = \"repo\" }\n\n[[pin]]";
    format!(
        "{}\n{checks}\n{ecosystems}",
        VALID
            .replace("trew/index/v3", "trew/index/v4")
            .replace("\n[[pin]]", rules)
    )
}

/// The three checks, one of each kind.
const CHECKS: &str = "[[dependabot]]\nrule = \"R-2\"\ncheck = \"ecosystems\"\n\n[[dependabot]]\nrule = \"R-3\"\ncheck = \"version-updates\"\ninterval = \"weekly\"\ncooldown_days = 7\n\n[[dependabot]]\nrule = \"R-4\"\ncheck = \"security-updates\"\n";

/// Two ecosystems.
const ECOSYSTEMS: &str = "[[ecosystem]]\nname = \"cargo\"\nfiles = [\"Cargo.toml\"]\nroots = [\"Cargo.lock\"]\nsecurity = true\n\n[[ecosystem]]\nname = \"docker\"\nfiles = [\"Dockerfile\"]\nsecurity = false\n";

#[test]
fn a_version_4_index_is_read_with_its_dependabot_checks_and_ecosystems() {
    let index = parse(&with_dependabot(CHECKS, ECOSYSTEMS)).unwrap();
    assert_eq!(index.dependabot.len(), 3);
    assert_eq!(index.ecosystem.len(), 2);
    let check = index
        .dependabot_of("R-2", std::path::Path::new(""))
        .unwrap();
    assert_eq!(check.rule(), "R-2");
    assert!(
        index
            .dependabot_of("EX-1", std::path::Path::new(""))
            .is_none()
    );
}

#[test]
fn a_version_3_index_with_dependabot_checks_is_refused_and_its_version_4_twin_is_read() {
    let v3 = with_dependabot(CHECKS, ECOSYSTEMS).replace("trew/index/v4", "trew/index/v3");
    assert!(parse(&v3).unwrap_err().contains("only trew/index/v4"));
    assert!(parse(&with_dependabot(CHECKS, ECOSYSTEMS)).is_ok());
}

#[test]
fn a_dependabot_check_that_breaks_the_index_is_refused() {
    for (checks, ecosystems, says) in [
        (
            CHECKS.replace("rule = \"R-4\"", "rule = \"R-9\""),
            ECOSYSTEMS.to_owned(),
            "R-9",
        ),
        (
            CHECKS.replace("rule = \"R-4\"", "rule = \"R-3\""),
            ECOSYSTEMS.to_owned(),
            "two dependabot checks",
        ),
        (
            CHECKS.replace("check = \"security-updates\"", "check = \"ecosystems\""),
            ECOSYSTEMS.to_owned(),
            "two dependabot checks",
        ),
        (
            CHECKS.replace("cooldown_days = 7\n", ""),
            ECOSYSTEMS.to_owned(),
            "cooldown_days",
        ),
        (CHECKS.to_owned(), String::new(), "no [[ecosystem]]"),
        (
            CHECKS.to_owned(),
            ECOSYSTEMS.replace("\"docker\"", "\"cargo\""),
            "listed twice",
        ),
        (
            CHECKS.to_owned(),
            ECOSYSTEMS.replace("[\"Dockerfile\"]", "[\"deploy/Dockerfile\"]"),
            "starts with `/`",
        ),
    ] {
        let refused = parse(&with_dependabot(&checks, &ecosystems)).unwrap_err();
        assert!(refused.contains(says), "{says}: {refused}");
    }
}

/// [`VALID`] as version 5, with R-2 and R-3 checked by `secrets`.
fn with_secrets(secrets: &str) -> String {
    let rules = "\"R-2\" = { group = \"language-version\", profile = \"repo\" }\n\"R-3\" = { group = \"language-version\", profile = \"repo\" }\n\n[[pin]]";
    format!(
        "{}\n{secrets}",
        VALID
            .replace("trew/index/v3", "trew/index/v5")
            .replace("\n[[pin]]", rules)
    )
}

/// The two secrets checks, one of each kind.
const SECRETS: &str = "[[secrets]]\nrule = \"R-2\"\ncheck = \"records\"\nexempt = [\"GITHUB_TOKEN\"]\n\n[[secrets]]\nrule = \"R-3\"\ncheck = \"rotation\"\n";

#[test]
fn a_version_5_index_is_read_with_its_secrets_checks() {
    let index = parse(&with_secrets(SECRETS)).unwrap();
    assert_eq!(index.secrets.len(), 2);
    assert_eq!(index.secrets_of("R-2").unwrap().rule(), "R-2");
    assert_eq!(index.secrets_of("R-3").unwrap().rule(), "R-3");
    assert!(index.secrets_of("EX-1").is_none());
}

#[test]
fn an_index_before_version_5_with_secrets_checks_is_refused_and_each_without_is_read() {
    for earlier in ["trew/index/v4", "trew/index/v3"] {
        let refused = with_secrets(SECRETS).replace("trew/index/v5", earlier);
        assert!(
            parse(&refused).unwrap_err().contains("only trew/index/v5"),
            "{earlier}"
        );
        let read = with_secrets("").replace("trew/index/v5", earlier);
        assert!(parse(&read).is_ok(), "{earlier}");
    }
    let v2 = format!(
        "{}\n[[secrets]]\nrule = \"EX-1\"\ncheck = \"rotation\"\n",
        version_2()
    );
    assert!(parse(&v2).unwrap_err().contains("only trew/index/v5"));
    assert!(parse(&version_2()).is_ok());
    assert!(parse(&with_dependabot(CHECKS, ECOSYSTEMS)).is_ok());
}

#[test]
fn a_secrets_check_that_breaks_the_index_is_refused() {
    for (secrets, says) in [
        (SECRETS.replace("rule = \"R-3\"", "rule = \"R-9\""), "R-9"),
        (
            SECRETS.replace("rule = \"R-3\"", "rule = \"R-2\""),
            "two secrets checks",
        ),
        (
            SECRETS.replace("check = \"rotation\"", "check = \"records\""),
            "two secrets checks",
        ),
        (
            SECRETS.replace(
                "check = \"rotation\"\n",
                "check = \"rotation\"\nexempt = [\"X\"]\n",
            ),
            "only a records check",
        ),
        (
            SECRETS.replace("[\"GITHUB_TOKEN\"]", "[\"GITHUB TOKEN\"]"),
            "GITHUB TOKEN",
        ),
        (
            SECRETS.replace("rule = \"R-3\"", "rule = \"EX-1\""),
            "a secrets check and a pin",
        ),
        (SECRETS.replace("rotation", "values"), "it is not an index"),
    ] {
        let refused = parse(&with_secrets(&secrets)).unwrap_err();
        assert!(refused.contains(says), "{says}: {refused}");
    }
}
