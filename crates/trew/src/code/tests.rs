use super::Code;

#[test]
fn a_code_of_three_segments_is_read() {
    let code = Code::new("team-x::checks::too_slow").unwrap();
    assert_eq!(code.as_str(), "team-x::checks::too_slow");
}

#[test]
fn text_that_is_not_three_lowercase_segments_is_refused() {
    for text in [
        "",
        "trew::checks",
        "trew::checks::timeout::more",
        "Trew::checks::timeout",
        "trew::check-s::timeout",
        "trew::checks::time out",
        "trew::::timeout",
    ] {
        assert!(Code::new(text).is_err(), "{text:?} was read");
    }
}

#[test]
fn trews_own_codes_are_valid_codes() {
    let code = Code::trew("checks", "timeout");
    assert_eq!(Code::new(code.as_str()).unwrap(), code);
}
