use super::*;
use crate::sources_fixture::Source;
use cjin_rows::WT;
use serde_json::json;

#[test]
fn records_only_known_path_inputs() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path();
    std::fs::write(target.join("kit.d"), "kit: src/lib.rs\n").unwrap();
    std::fs::write(target.join("test.d"), "test: src/lib.rs\n# env-dep:CARGO_MANIFEST_DIR=/here/kit\n").unwrap();
    let artifact = |file: &str| json!({
        "reason":"compiler-artifact", "package_id":"path#kit", "profile":{"test":true},
        "filenames":[target.join(file)]
    }).to_string();
    let input = Row::new(WT, "src/lib.rs", "current");
    let folder = Row::new("folder", "CARGO_MANIFEST_DIR", cjin_rows::blob_id(b"/here"));
    let script = Row::new(WT, "build.rs", "current");
    for (case, source, targets, files, script_rows, expected) in [
        ("path", None, json!([]), vec!["libkit.rlib"], Some(vec![script.clone()]), Some(vec![script, input.clone()])),
        ("pinned", Some("registry"), json!([]), vec!["kit"], Some(vec![]), None),
        ("missing", None, json!([]), vec!["kit", "missing"], Some(vec![]), None),
        ("folder", None, json!([]), vec!["kit", "test"], Some(vec![]), Some(vec![input, folder])),
        ("unknown script", None, json!([]), vec!["kit"], None, None),
        ("missing script run", None, json!([{"kind":["custom-build"]}]), vec!["kit"], Some(vec![]), None),
        ("no artifacts", None, json!([]), vec![], Some(vec![]), None),
    ] {
        let meta = json!({"packages":[{"id":"path#kit", "name":"kit", "version":"1.0.0", "source":source, "targets":targets}]});
        let compiled = HashMap::from([("path#kit".into(), Compiled { library: None, script: script_rows })]);
        let out = files.into_iter().map(artifact).collect::<Vec<_>>().join("\n");
        let mut want = Sources::new();
        if let Some(mut rows) = expected {
            rows.sort();
            want.insert("kit@1.0.0".into(), rows);
        }
        assert_eq!(built_sources(&out, &compiled, Source.top(), target, &meta, &Source, &BTreeSet::new()), want, "{case}");
    }
}
