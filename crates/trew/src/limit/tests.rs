use std::path::{Path, PathBuf};

use super::{Counted, CountedFile, Limit, LimitEntry, Uncounted};

/// Returns the limit of 200 words for each file named `files`, or why it is
/// refused.
fn limit(files: &str) -> Result<Limit, String> {
    let entry = LimitEntry {
        rule: "R-1".to_owned(),
        files: files.to_owned(),
        max_words: 200,
    };
    Limit::from_entry(&entry, Path::new("ui"))
}

/// Returns a count of `words` in `file`, which may hold `max_words`.
fn file(file: &str, words: u64, max_words: u32) -> CountedFile {
    CountedFile {
        file: PathBuf::from(file),
        words,
        max_words,
        reason: None,
    }
}

#[test]
fn files_takes_one_file_name_and_refuses_a_folder_a_pattern_and_a_dot_name() {
    for name in ["NOTES.md", ".notes", "my notes.md", "notes{1}.md"] {
        assert_eq!(limit(name).unwrap().files(), name);
    }
    for name in [
        "",
        ".",
        "..",
        "/",
        "docs/NOTES.md",
        "docs/",
        "docs\\NOTES.md",
        "*.md",
        "NOTE?.md",
        "[N]OTES.md",
        "C:NOTES.md",
    ] {
        let refused = limit(name).unwrap_err();
        assert!(refused.contains("one file name"), "{name}: {refused}");
    }
}

#[test]
fn an_exception_is_counted_for_its_own_file_with_its_reason_in_one_line() {
    let mut limit = limit("NOTES.md").unwrap();
    limit
        .raise("src/NOTES.md", 300, " It covers\n  two tools. ")
        .unwrap();
    let raised = limit.count(
        PathBuf::from("ui/src/NOTES.md"),
        "one two\u{a0}three\n\nfour",
    );
    assert_eq!((raised.words, raised.max_words), (4, 300));
    assert_eq!(raised.reason.as_deref(), Some("It covers two tools."));
    let other = limit.count(PathBuf::from("ui/NOTES.md"), "");
    assert_eq!((other.words, other.max_words), (0, 200));
    assert_eq!(other.reason, None);
}

#[test]
fn a_path_the_limit_cannot_cover_is_refused_and_its_twin_is_read_once() {
    let mut limit = limit("NOTES.md").unwrap();
    for path in ["notes.md", "../NOTES.md", "src/", "/NOTES.md", ""] {
        let refused = limit.raise(path, 300, "why").unwrap_err();
        assert!(
            refused.contains("files named NOTES.md"),
            "{path}: {refused}"
        );
    }
    assert!(limit.raise("NOTES.md", 300, "why").is_ok());
    assert!(
        limit
            .raise("NOTES.md", 300, "why")
            .unwrap_err()
            .contains("twice")
    );
}

#[test]
fn the_file_furthest_past_its_own_limit_comes_first() {
    let mut counted = Counted::new(200);
    counted.files = vec![
        file("b", 150, 200),
        file("raised", 352, 400),
        file("a", 150, 200),
        file("over", 201, 200),
        file("further", 420, 400),
    ];
    counted.sort();
    let order: Vec<&Path> = counted
        .files
        .iter()
        .map(|file| file.file.as_path())
        .collect();
    assert_eq!(
        order,
        ["further", "over", "raised", "a", "b"].map(Path::new)
    );
}

#[test]
fn the_files_that_could_not_be_counted_are_named_by_the_first_and_a_number() {
    let mut counted = Counted::new(200);
    assert_eq!(counted.uncounted_words(), None);
    let uncounted = |file: &str| Uncounted {
        file: PathBuf::from(file),
        why: format!("{file} is not UTF-8"),
    };
    counted.uncounted.push(uncounted("a"));
    assert_eq!(counted.uncounted_words().unwrap(), "a is not UTF-8");
    counted.uncounted.push(uncounted("b"));
    assert_eq!(
        counted.uncounted_words().unwrap(),
        "a is not UTF-8, and 1 more file cannot be counted"
    );
}
