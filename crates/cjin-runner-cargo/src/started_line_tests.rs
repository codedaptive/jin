use super::started_line;

#[test]
fn started_line_describes_the_selected_cache_or_none() {
    for (base, from, expected) in [
        ("abc", Some("def"), "cargo: this build started from the Cargo build cache of commit def (base abc)."),
        ("abc", None, "cargo: this build started from no Cargo build cache (base abc)."),
    ] {
        assert_eq!(started_line(base, from), expected, "{from:?}");
    }
}
