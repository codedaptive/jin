use super::recorded;
use std::fs;

#[test]
fn recorded_needs_a_sources_line() {
    for (text, expected) in [
        (None, false),
        (Some("abc\n/top\n/build\n"), false),
        (Some("abc\n/top\n/build\n{}\n"), true),
        (Some("abc\n/top\n/build\ninvalid\n"), false),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let cache = dir.path().join("abc");
        if let Some(text) = text {
            fs::create_dir(&cache).unwrap();
            fs::write(cache.join(".cjin-origin"), text).unwrap();
        }
        assert_eq!(recorded(&cache), expected, "{text:?}");
    }
}
