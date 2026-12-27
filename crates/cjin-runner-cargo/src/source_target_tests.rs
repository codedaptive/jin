// codechi:test zut
use super::source_target::source_target;
use serde_json::json;
use std::path::Path;

#[test]
fn source_names_one_harness_under_top() {
    let target = |kind: &str, name: &str, path: &str| json!({"kind": [kind], "name": name, "src_path": path});
    let test = target("test", "it", "/repo/a/tests/it.rs");
    let example = target("example", "demo", "/repo/a/tests/it.rs");
    for (targets, source, expected) in [
        (vec![example.clone(), test.clone()], "a/tests/it.rs", Some(("test", "it".into()))),
        (vec![target("lib", "a", "/repo/a/src/lib.rs")], "a/src/lib.rs", Some(("unit", "a".into()))),
        (vec![target("bin", "tool", r"/repo/a\src\main.rs")], "a/src/main.rs", Some(("bin", "tool".into()))),
        (vec![test.clone()], "a/tests", None),
        (vec![target("test", "it", "/other/a/tests/it.rs")], "a/tests/it.rs", None),
        (vec![test, target("test", "other", "/repo/a/tests/it.rs")], "a/tests/it.rs", None),
        (vec![example], "a/tests/it.rs", None),
    ] {
        assert_eq!(source_target(&targets, Path::new("/repo"), source), expected, "{source}: {targets:?}");
    }
}
