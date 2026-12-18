// codechi:test zut
mod ignored_line {
    use crate::ignored_line::ignored_line;

    #[test]
    fn ignored_line_matches_count() {
        for (count, expected) in [
            (0, None),
            (1, Some("1 ignored test not run; --include-ignored to run them")),
            (3, Some("3 ignored tests not run; --include-ignored to run them")),
        ] {
            assert_eq!(ignored_line(count).as_deref(), expected, "count {count}");
        }
    }
}
