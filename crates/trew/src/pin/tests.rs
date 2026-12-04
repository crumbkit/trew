use std::path::Path;

use super::{Pin, PinEntry};

/// Writes `bytes` to the file at `path`.
fn write(path: impl AsRef<Path>, bytes: impl AsRef<[u8]>) {
    #[expect(
        clippy::disallowed_methods,
        reason = "the test writes its fixture files"
    )]
    std::fs::write(path, bytes).unwrap();
}

/// Returns the pin that `toml`, one `[[pin]]` entry's keys, declares.
fn pin(toml: &str) -> Result<Pin, String> {
    let entry: PinEntry = toml::from_str(toml).map_err(|error| error.message().to_owned())?;
    Pin::from_entry(&entry, Path::new(""))
}

/// Returns whether the pin of `toml` holds in a folder holding `file`
/// with `text`.
fn holds(toml: &str, file: &str, text: &str) -> bool {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    write(path, text);
    pin(toml).unwrap().judge(dir.path()).is_ok()
}

const KEY: &str =
    "rule = \"R-1\"\nfile = \"tool.toml\"\nkey = \"tool.channel\"\nrelease = \"x.y.z\"\n";
const LINE: &str =
    "rule = \"R-1\"\nfile = \".version\"\nline = \"first\"\nrelease = \"[v]x.y.z\"\n";
const PREFIX: &str =
    "rule = \"R-1\"\nfile = \"main.ex\"\nprefix = \"// tools-version:\"\nrelease = \"x.y[.z]\"\n";
const FIRST_PREFIX: &str = "rule = \"R-1\"\nfile = \"main.ex\"\nline = \"first\"\nprefix = \"// tools-version:\"\nrelease = \"x.y[.z]\"\n";

#[test]
fn a_key_pin_holds_only_when_the_string_at_the_key_is_exactly_a_release() {
    assert!(holds(KEY, "tool.toml", "[tool]\nchannel = \"1.100.0\"\n"));
    assert!(holds(
        KEY,
        "tool.toml",
        "tool = { channel = \"1.100.0\" }\n"
    ));
    assert!(holds(KEY, "tool.toml", "tool.channel = '1.100.0'\n"));
    assert!(!holds(KEY, "tool.toml", "[tool]\nchannel = \"1.100\"\n"));
    assert!(!holds(KEY, "tool.toml", "[tool]\nchannel = \"1.100.0 \"\n"));
    assert!(!holds(KEY, "tool.toml", "[tool]\nchannel = \"stable\"\n"));
    assert!(!holds(KEY, "tool.toml", "[tool]\nchannel = 1\n"));
    assert!(!holds(KEY, "tool.toml", "channel = \"1.100.0\"\n"));
    assert!(!holds(
        KEY,
        "tool.toml",
        "[tool]\nchannel = \"1.100.0\"\n[broken\n"
    ));
}

#[test]
fn a_first_line_pin_holds_when_the_release_starts_the_line_and_only_whitespace_follows() {
    assert!(holds(LINE, ".version", "26.13.0\n"));
    assert!(holds(LINE, ".version", "v26.13.0\n"));
    assert!(holds(LINE, ".version", "26.13.0 \t\r\nanything\n"));
    assert!(holds(LINE, ".version", "26.13.0"));
    assert!(holds(LINE, ".version", "26.1\r3.0\n"));
    assert!(!holds(LINE, ".version", "26.13\n"));
    assert!(!holds(LINE, ".version", " 26.13.0\n"));
    assert!(!holds(LINE, ".version", "26.13.0 lts\n"));
    assert!(!holds(LINE, ".version", "vv26.13.0\n"));
    assert!(!holds(LINE, ".version", "\n26.13.0\n"));
    assert!(!holds(LINE, ".version", "26.13.0\u{a0}\n"));
}

#[test]
fn a_prefix_pin_reads_the_first_line_that_starts_with_the_prefix_and_anything_may_follow() {
    assert!(holds(PREFIX, "main.ex", "// tools-version:6.2\n"));
    assert!(holds(
        PREFIX,
        "main.ex",
        "//tools-version: 6.2.1 trailing\n"
    ));
    assert!(holds(PREFIX, "main.ex", "//\t tools-version:\t6.2\n"));
    assert!(holds(PREFIX, "main.ex", "main\n// tools-version: 6.2\n"));
    assert!(!holds(
        PREFIX,
        "main.ex",
        "main\n// tools-version: six\n// tools-version: 6.2\n"
    ));
    assert!(!holds(PREFIX, "main.ex", " // tools-version: 6.2\n"));
    assert!(!holds(PREFIX, "main.ex", "// tools-version: 6\n"));
    assert!(!holds(PREFIX, "main.ex", "main\n"));
}

#[test]
fn a_prefix_pin_on_the_first_line_reads_only_that_line() {
    assert!(holds(
        FIRST_PREFIX,
        "main.ex",
        "// tools-version: 6.2\nmain\n"
    ));
    assert!(!holds(
        FIRST_PREFIX,
        "main.ex",
        "main\n// tools-version: 6.2\n"
    ));
}

#[test]
fn each_release_shape_admits_its_own_releases_and_refuses_the_others() {
    let shape = |release: &str| {
        format!("rule = \"R-1\"\nfile = \"v\"\nline = \"first\"\nrelease = \"{release}\"\n")
    };
    for (release, admitted, refused) in [
        (
            "x.y.z",
            &["1.2.3", "10.20.30"][..],
            &["1.2", "1.2.3.4", "v1.2.3"][..],
        ),
        ("x.y", &["1.2", "27.1"], &["1.2.3", "1", "1.x"]),
        ("x.y[.z]", &["1.2", "1.2.3"], &["1", "1.2.3.4", "1.2."]),
        ("[v]x.y.z", &["1.2.3", "v1.2.3"], &["V1.2.3", "v1.2"]),
        ("[go]x.y.z", &["go1.27.3", "1.27.3"], &["g1.27.3"]),
    ] {
        for text in admitted {
            assert!(holds(&shape(release), "v", text), "{release} admits {text}");
        }
        for text in refused {
            assert!(
                !holds(&shape(release), "v", text),
                "{release} refuses {text}"
            );
        }
    }
}

#[test]
fn a_missing_file_or_a_folder_fails_the_pin_naming_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let missing = pin(LINE).unwrap().judge(dir.path()).unwrap_err();
    assert!(missing.contains(".version"), "{missing}");
    std::fs::create_dir(dir.path().join(".version")).unwrap();
    let folder = pin(LINE).unwrap().judge(dir.path()).unwrap_err();
    assert!(folder.contains(".version"), "{folder}");
    assert!(holds(LINE, ".version", "1.2.3\n"));
}

#[test]
fn a_file_that_is_not_utf8_fails_the_pin() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path().join(".version"), b"1.2.3\n\xff\n");
    assert!(pin(LINE).unwrap().judge(dir.path()).is_err());
}

#[test]
fn a_pin_is_read_relative_to_its_folder() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("ui")).unwrap();
    write(dir.path().join("ui/.version"), "1.2.3\n");
    let entry: PinEntry = toml::from_str(LINE).unwrap();
    let in_ui = Pin::from_entry(&entry, Path::new("ui")).unwrap();
    assert!(in_ui.judge(dir.path()).is_ok());
    assert!(pin(LINE).unwrap().judge(dir.path()).is_err());
}

#[test]
fn a_malformed_pin_is_refused_and_each_admitted_twin_is_read() {
    let base = "rule = \"R-1\"\nrelease = \"x.y.z\"\n";
    for refused in [
        format!("{base}file = \"v\"\n"),
        format!("{base}file = \"v\"\nkey = \"a\"\nline = \"first\"\n"),
        format!("{base}file = \"v\"\nkey = \"a\"\nprefix = \"p\"\n"),
        format!("{base}file = \"v\"\nkey = \"a..b\"\n"),
        format!("{base}file = \"v\"\nkey = \"a b\"\n"),
        format!("{base}file = \"v\"\nline = \"last\"\n"),
        format!("{base}file = \"v\"\nprefix = \" \t\"\n"),
        format!("{base}file = \"../v\"\nline = \"first\"\n"),
        format!("{base}file = \"a/./v\"\nline = \"first\"\n"),
        format!("{base}file = \"a//v\"\nline = \"first\"\n"),
        format!("{base}file = \"/v\"\nline = \"first\"\n"),
        format!("{base}file = \"a\\\\v\"\nline = \"first\"\n"),
        format!("{base}file = \"C:v\"\nline = \"first\"\n"),
        format!("{base}file = \"\"\nline = \"first\"\n"),
        "rule = \"R 1\"\nrelease = \"x.y.z\"\nfile = \"v\"\nline = \"first\"\n".to_owned(),
        "rule = \"R-1\"\nrelease = \"x.y.z.w\"\nfile = \"v\"\nline = \"first\"\n".to_owned(),
        "rule = \"R-1\"\nrelease = \"[1]x.y\"\nfile = \"v\"\nline = \"first\"\n".to_owned(),
        "rule = \"R-1\"\nrelease = \"x.y\"\nfile = \"v\"\nline = \"first\"\ncolour = \"red\"\n"
            .to_owned(),
    ] {
        assert!(pin(&refused).is_err(), "{refused}");
    }
    for admitted in [
        format!("{base}file = \"v\"\nkey = \"a.b-c.d_e\"\n"),
        format!("{base}file = \"v\"\nline = \"first\"\n"),
        format!("{base}file = \"v\"\nprefix = \"p\"\n"),
        format!("{base}file = \"v\"\nline = \"first\"\nprefix = \"p\"\n"),
        format!("{base}file = \"a/b/v\"\nline = \"first\"\n"),
    ] {
        assert!(pin(&admitted).is_ok(), "{admitted}");
    }
}

#[test]
fn a_key_pin_parses_toml_where_the_line_matching_of_version_0_1_0_differed() {
    let file = "tool.toml";
    for (text, holds_now) in [
        ("channel = \"1.100.0\"\n", false),
        ("[other]\nchannel = \"1.100.0\"\n", false),
        ("[tool]\nchannel = \"1.100.0\"\n[broken\n", false),
        ("\u{feff}[tool]\nchannel = \"1.100.0\"\n", false),
        ("tool = { channel = \"1.100.0\" }\n", true),
        ("tool.channel = \"1.100.0\"\n", true),
        ("[tool]\nchannel = \"1.100\\u002e0\"\n", true),
        ("[tool]\nchannel = \"\"\"1.100.0\"\"\"\n", true),
    ] {
        assert_eq!(holds(KEY, file, text), holds_now, "{text:?}");
    }
}
