use super::parse_listing::parse_listing;

#[test]
fn paths_are_sorted_and_each_kept_once() {
    assert_eq!(parse_listing(b"b\0a\0b\0").unwrap(), ["a", "b"]);
}

#[test]
fn empty_pieces_are_dropped() {
    assert_eq!(parse_listing(b"\0src/x.rs\0\0README\0").unwrap(), ["README", "src/x.rs"]);
}

#[test]
fn empty_output_lists_nothing() {
    assert_eq!(parse_listing(b"").unwrap(), Vec::<String>::new());
}

#[test]
fn a_path_without_a_trailing_nul_is_kept() {
    assert_eq!(parse_listing(b"a b/c d").unwrap(), ["a b/c d"]);
}

#[test]
fn a_path_that_is_not_utf8_is_an_error_naming_it() {
    let err = parse_listing(b"ok\0bad\xff.rs\0").unwrap_err();
    assert!(err.contains("bad\u{fffd}.rs"), "{err}");
}
