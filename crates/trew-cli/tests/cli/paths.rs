//! The characters of a path that a terminal acts on or does not show:
//! standards.toml names no path that holds one, and the text output shows
//! one in any other path as a code, on the line it belongs to. The JSON
//! documents hold each path as it is.

use std::path::Path;

use crate::support::{HEAD, assert_exit, json_of, repository, results, rule, standards, trew};

/// A file name that holds a line feed, an escape, a right-to-left
/// override, a zero-width space and a line separator.
const NAME: &str = "a\n\u{1b}\u{202e}\u{200b}\u{2028}b";

/// [`NAME`] as the text output shows it.
const SHOWN: &str = "a\\n\\u{1b}\\u{202e}\\u{200b}\\u{2028}b";

/// A file name of letters, spaces and the two joiners, as Persian and an
/// emoji sequence need them.
const JOINED: &str = "می\u{200c}خواهم größe 👩\u{200d}🚀";

/// [`JOINED`] as the text output shows it.
const JOINED_SHOWN: &str = "می\\u{200c}خواهم größe 👩\\u{200d}🚀";

/// Forty words.
const WORDS: &str =
    "a b c d e f g h i j a b c d e f g h i j a b c d e f g h i j a b c d e f g h i j";

/// An adoption map of `example-standards` that binds `BASE-1`.
const MAP: &str = "schema = \"example-standards/adoption/v1\"\n[[binding]]\nrule = \"BASE-1\"\n";

/// Returns `text` as a TOML or YAML string in double quotes.
fn quoted(text: &str) -> String {
    let mut quoted = String::from("\"");
    for character in text.chars() {
        if character.is_control() || ('\u{2000}'..'\u{2100}').contains(&character) {
            quoted.push_str(&format!("\\u{:04x}", u32::from(character)));
        } else {
            quoted.push(character);
        }
    }
    quoted.push('"');
    quoted
}

/// Returns the index of `example-standards`, whose one rule is `BASE-1`,
/// ending with `tables`.
fn index(tables: &str) -> String {
    format!(
        "schema = \"trew/index/v4\"\nstandard = \"example-standards\"\nsource = \"acme/example-standards\"\ncommit = \"3ecc7f5764b4cb3b0be4a3327b21512e0a1c1361\"\ngroups_commit = \"6d822f58355cab131b73bda9e203ab07e2214675\"\n\n[groups]\n\"size\" = \"Size\"\n\n[rules]\n\"BASE-1\" = {{ group = \"size\", profile = \"base\" }}\n\n{tables}"
    )
}

/// Returns a repository that adopts [`MAP`] with the index that ends with
/// `tables`, and holds `files` too.
fn adopting(tables: &str, files: &[(&str, &str)]) -> tempfile::TempDir {
    let standards = format!("{HEAD}[[adopt]]\nfile = \"map.toml\"\nindex = \"index.toml\"\n");
    let index = index(tables);
    let mut all = vec![
        ("standards.toml", standards.as_str()),
        ("map.toml", MAP),
        ("index.toml", index.as_str()),
    ];
    all.extend_from_slice(files);
    repository(&all)
}

/// Runs `trew` with `args` in `dir`, checks that it exits with `code` and
/// that neither stream holds a character of [`NAME`] or [`JOINED`] that the
/// text shows as a code, and returns the two streams. A line feed of `NAME`
/// would start a line, after its indent, with the rest of the name.
fn shown(dir: &Path, args: &[&str], code: i32) -> (String, String) {
    let output = trew(dir, args);
    assert_exit(&output, code);
    let streams = [output.stdout, output.stderr].map(|bytes| String::from_utf8(bytes).unwrap());
    for stream in &streams {
        for raw in [
            '\u{1b}', '\u{202e}', '\u{200b}', '\u{200c}', '\u{200d}', '\u{2028}',
        ] {
            assert!(!stream.contains(raw), "{raw:?} in {stream:?}");
        }
        assert!(
            !stream
                .lines()
                .any(|line| line.trim_start().starts_with("\\u{1b}")),
            "{stream:?}"
        );
    }
    streams.into()
}

#[test]
fn each_path_of_standards_toml_with_such_a_character_is_refused_naming_the_setting() {
    let group = "[[group]]\nname = \"size\"\n";
    for (body, setting) in [
        ("[layout]\nplans = PATH\n", "`plans` of `[layout]`"),
        ("[layout]\nadrs = PATH\n", "`adrs` of `[layout]`"),
        ("[layout]\ndocs = PATH\n", "`docs` of `[layout]`"),
        ("[[adopt]]\nfile = PATH\n", "`file` of `[[adopt]]`"),
        (
            "[[adopt]]\nfile = \"map.toml\"\nindex = PATH\n",
            "`index` of `[[adopt]]`",
        ),
        (
            &format!(
                "{group}[[group.pin]]\nrule = \"a\"\nfile = PATH\nline = \"first\"\nrelease = \"x.y\"\n"
            ),
            "`file` of `[[group.pin]]`",
        ),
        (
            &format!("{group}[[group.limit]]\nrule = \"a\"\nfiles = PATH\nmax_words = 9\n"),
            "`files` of `[[group.limit]]`",
        ),
    ] {
        for (character, code) in [
            ('\n', "\\u{a}"),
            ('\u{1b}', "\\u{1b}"),
            ('\u{ad}', "\\u{ad}"),
            ('\u{202e}', "\\u{202e}"),
            ('\u{2028}', "\\u{2028}"),
        ] {
            let path = quoted(&format!("docs{character}a"));
            let dir = standards(&body.replace("PATH", &path));
            for command in ["validate", "list", "report"] {
                let (stdout, stderr) = shown(dir.path(), &[command], 1);
                assert_eq!(stdout, "");
                assert!(stderr.contains("trew::standards::invalid"), "{stderr}");
                let says = format!("{setting} holds the character {code}, ");
                assert!(stderr.contains(&says), "{says} in {stderr}");
            }
        }
    }
}

#[test]
fn a_path_of_standards_toml_takes_letters_spaces_and_joiners_and_shows_a_joiner_as_a_code() {
    let path = quoted(JOINED);
    let standards =
        format!("{HEAD}[layout]\ndocs = {path}\n[[adopt]]\nfile = \"map.toml\"\nindex = {path}\n");
    let index = index("").replace("BASE-1", "BASE-2");
    let folder = format!("{JOINED}/a.md");
    let dir = repository(&[
        (
            "standards.toml",
            &standards.replace("index = \"", "index = \"i/"),
        ),
        ("map.toml", MAP),
        (&folder, "words"),
        (&format!("i/{JOINED}"), &index),
    ]);
    let (stdout, _) = shown(dir.path(), &["validate"], 0);
    assert!(
        stdout.contains(&format!("The layout folders exist: {JOINED_SHOWN}.")),
        "{stdout}"
    );
    assert!(
        stdout.contains(&format!("is not in the index i/{JOINED_SHOWN} of")),
        "{stdout}"
    );
    let (_, stderr) = shown(dir.path(), &["report"], 0);
    assert!(
        stderr.contains(&format!("is not in the index i/{JOINED_SHOWN} of")),
        "{stderr}"
    );
    let document = json_of(&trew(dir.path(), &["validate", "--json"]));
    assert_eq!(document["data"]["layout"][0], JOINED);
}

#[test]
fn validate_shows_a_layout_file_on_one_line_and_its_json_holds_the_name() {
    let file = format!("docs/{NAME}.md");
    let dir = repository(&[
        (
            "standards.toml",
            &format!("{HEAD}[layout]\ndocs = \"docs\"\nmax_words = 10\n"),
        ),
        (&file, WORDS),
    ]);
    let (stdout, _) = shown(dir.path(), &["validate"], 0);
    assert!(
        stdout.contains(&format!("\nwarning: docs/{SHOWN}.md holds 40 words, over")),
        "{stdout}"
    );
    let document = json_of(&trew(dir.path(), &["validate", "--json"]));
    assert_eq!(document["data"]["warnings"][0]["file"], file);
}

#[test]
fn the_notes_of_report_show_the_results_file_and_the_out_file_on_one_line() {
    let large = format!(
        "{}{}",
        results("{\"id\": \"local/a\", \"result\": \"pass\"}"),
        " ".repeat(usize::try_from(trew::RESULTS_WARN_BYTES).unwrap())
    );
    let dir = repository(&[
        ("standards.toml", &format!("{HEAD}{}", rule("a"))),
        (NAME, &large),
    ]);
    let out = format!("{NAME}.json");
    let (_, stderr) = shown(dir.path(), &["report", "--results", NAME, "--out", &out], 0);
    assert!(
        stderr.contains(&format!("warning: {SHOWN} holds ")),
        "{stderr}"
    );
    assert!(
        stderr.contains(&format!("Wrote trew/compliance-report/v1 to {SHOWN}.json.")),
        "{stderr}"
    );
    assert!(dir.path().join(out).is_file());
}

#[test]
fn a_pin_of_an_index_shows_its_file_on_one_line_and_the_json_keeps_its_rows() {
    let dir = adopting(
        &format!(
            "[[pin]]\nrule = \"BASE-1\"\nfile = {}\nline = \"first\"\nrelease = \"x.y\"\n",
            quoted(NAME)
        ),
        &[(NAME, "none")],
    );
    let (stdout, _) = shown(dir.path(), &["report"], 0);
    let says = format!("{SHOWN} does not hold a release x.y on its first line");
    assert!(stdout.contains(&says), "{stdout}");
    let row = &json_of(&trew(dir.path(), &["report", "--json"]))["data"][0];
    assert_eq!(row["detail"], "a");
    assert_eq!(
        row["lines"][0],
        "\u{1b}\u{202e}\u{200b}\u{2028}b does not hold a release x.y on its first line"
    );
}

#[test]
fn a_word_limit_shows_each_file_on_one_line_and_the_json_holds_its_path() {
    let limit = "[[limit]]\nrule = \"BASE-1\"\nfiles = \"NOTES.md\"\nmax_words = 5\n";
    let (first, second) = (format!("1{NAME}/NOTES.md"), format!("2{NAME}/NOTES.md"));
    let dir = adopting(limit, &[(&first, WORDS), (&second, WORDS)]);
    std::fs::create_dir(dir.path().join(format!("3{NAME}"))).unwrap();
    std::fs::write(dir.path().join(format!("3{NAME}/NOTES.md")), b"\xff").unwrap();
    let (stdout, _) = shown(dir.path(), &["report"], 0);
    for says in [
        format!("1{SHOWN}/NOTES.md holds 40 words, over its limit of 5\n"),
        format!("\n  2{SHOWN}/NOTES.md holds 40 words, over its limit of 5\n"),
        format!("\n  3{SHOWN}/NOTES.md is not UTF-8\n"),
    ] {
        assert!(stdout.contains(&says), "{says} in {stdout}");
    }
    let row = &json_of(&trew(dir.path(), &["report", "--json"]))["data"][0];
    assert_eq!(row["limit"]["files"][0]["file"], first);
    assert_eq!(row["detail"], "1a");
}

#[test]
fn a_dependabot_check_shows_each_folder_on_one_line() {
    let ecosystem = "[[ecosystem]]\nname = \"cargo\"\nfiles = [\"Cargo.toml\"]\nsecurity = true\n";
    let check =
        |kind: &str| format!("[[dependabot]]\nrule = \"BASE-1\"\ncheck = \"{kind}\"\n{ecosystem}");
    let (first, second) = (format!("1{NAME}/Cargo.toml"), format!("2{NAME}/Cargo.toml"));
    let dir = adopting(
        &check("ecosystems"),
        &[
            (&first, ""),
            (&second, ""),
            (".github/dependabot.yml", "updates: []\n"),
        ],
    );
    let (stdout, _) = shown(dir.path(), &["report"], 0);
    let says = |number: u8| {
        format!(
            "cargo has no entry for /{number}{SHOWN}, which {number}{SHOWN}/Cargo.toml implies\n"
        )
    };
    assert!(stdout.contains(&says(1)), "{stdout}");
    assert!(stdout.contains(&format!("\n  {}", says(2))), "{stdout}");

    let entry = format!(
        "updates:\n  - package-ecosystem: cargo\n    directory: {}\n",
        quoted(NAME)
    );
    let dir = adopting(
        &check("security-updates"),
        &[(".github/dependabot.yml", &entry)],
    );
    let (stdout, _) = shown(dir.path(), &["report"], 0);
    assert!(
        stdout.contains(&format!("the cargo entry for {SHOWN} has 0 groups")),
        "{stdout}"
    );
}

#[test]
fn a_failure_shows_the_path_of_a_flag_as_codes_and_its_json_holds_the_path() {
    let dir = standards(&rule("a"));
    let out = format!("none/{NAME}");
    for (args, says) in [
        (
            ["report", "--results", NAME],
            format!("{SHOWN}: the file cannot be read"),
        ),
        (
            ["report", "--out", &out],
            format!("none/{SHOWN} could not be written"),
        ),
    ] {
        let (_, stderr) = shown(dir.path(), &args, 1);
        assert!(stderr.contains(&says), "{stderr}");
        let [command, flag, path] = args;
        let output = trew(dir.path(), &[command, flag, path, "--json"]);
        assert_exit(&output, 1);
        let printed = [output.stdout, output.stderr].concat();
        assert!(String::from_utf8(printed).unwrap().contains('\u{2028}'));
    }
}

#[test]
fn the_output_of_a_results_file_keeps_its_lines_under_the_row() {
    let dir = standards(&rule("a"));
    let supplied = results(
        "{\"id\": \"local/a\", \"result\": \"fail\", \"output\": \"first\\nsecond \\u202e\\u2028x\\nthird\"}",
    );
    std::fs::write(dir.path().join("results.json"), supplied).unwrap();
    let (stdout, _) = shown(dir.path(), &["report", "--results", "results.json"], 0);
    assert!(
        stdout.contains("first\n  second \\u{202e}\\u{2028}x\n  third\n"),
        "{stdout}"
    );
}

#[test]
fn list_shows_the_text_and_the_check_of_a_rule_as_codes() {
    let text = "a\n\u{2028}b";
    let said = quoted(text);
    let dir = standards(&format!(
        "[[rule]]\nid = \"a\"\ntext = {said}\ncheck = {said}\n"
    ));
    let (stdout, _) = shown(dir.path(), &["list", "--long"], 0);
    assert_eq!(stdout.matches("a\\n\\u{2028}b").count(), 2, "{stdout}");
    let row = &json_of(&trew(dir.path(), &["list", "--long", "--json"]))["data"][0];
    assert_eq!(row["text"], text);
    assert_eq!(row["check"], text);
}
