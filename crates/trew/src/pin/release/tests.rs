use super::Release;

/// Returns what follows a release of `shape` at the start of `text`.
fn after<'a>(shape: &str, text: &'a str) -> Option<&'a str> {
    Release::parse(shape).unwrap().after(text)
}

#[test]
fn a_release_is_taken_whole_with_its_optional_parts_and_what_follows_is_returned() {
    assert_eq!(after("x.y.z", "1.2.3 rest"), Some(" rest"));
    assert_eq!(after("x.y", "1.2.3"), Some(".3"));
    assert_eq!(after("x.y[.z]", "1.2.3-beta"), Some("-beta"));
    assert_eq!(after("x.y[.z]", "1.2.x"), Some(".x"));
    assert_eq!(after("[v]x.y.z", "v1.2.3"), Some(""));
    assert_eq!(after("[v]x.y.z", "1.2.3"), Some(""));
    assert_eq!(after("x.y.z", "1.2"), None);
    assert_eq!(after("[go]x.y.z", "g1.2.3"), None);
}

#[test]
fn a_shape_other_than_the_three_with_an_optional_lead_of_letters_is_refused() {
    for shape in ["x.y.z", "x.y", "x.y[.z]", "[v]x.y.z", "[go]x.y"] {
        assert!(Release::parse(shape).is_some(), "{shape}");
    }
    for shape in [
        "x", "x.y.z.w", "[]x.y", "[1]x.y", "[v x.y", "vx.y.z", "x.y[.z", "",
    ] {
        assert!(Release::parse(shape).is_none(), "{shape}");
    }
}
