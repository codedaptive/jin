// codechi:test zut
use std::fs;

#[test]
fn remove_cache_removes_present_and_ignores_absent() {
    for (case, present) in [("present", true), ("absent", false)] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cache");
        if present {
            fs::create_dir(&path).unwrap();
            fs::write(path.join("artifact"), "cached").unwrap();
        }
        crate::remove_cache(dir.path(), "cache");
        assert!(!path.exists(), "{case}");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0, "{case}");
    }
}
