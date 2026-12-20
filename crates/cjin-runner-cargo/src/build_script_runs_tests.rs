// codechi:test zut
use super::*;
use std::fs;

#[test]
fn build_script_runs() {
    let target = tempfile::tempdir().unwrap();
    let run = target.path().join("build/one-2222222222222222");
    let out = run.join("out");
    fs::create_dir_all(&out).unwrap();
    let files = [out.join("gen.rs"), run.join("output"), run.join("root-output")].map(|path| {
        fs::write(&path, "generated").unwrap();
        path.canonicalize().unwrap()
    });
    let script = |hash: &str| {
        let path = target.path().join(format!("build/one-{hash}/build-script-build"));
        let message = serde_json::json!({"package_id":"one", "filenames":[path],
            "target":{"kind":["custom-build"], "name":"build-script-build"}});
        Producer::new("one", Path::new("/work"), &message, &path, Path::new("/work"), target.path())
    };
    let first = script("0000000000000000");
    let second = script("1111111111111111");
    for (case, package, producers, expected, others) in [
        ("one script", "one", vec![&first], &files[..], 0),
        ("two scripts", "one", vec![&first, &second], &files[..], 1),
        ("no matching script", "other", vec![&first], &files[..0], 0),
    ] {
        let mut artifacts = Artifacts::default();
        let units = producers.into_iter().map(|p| (p.unit.clone(), p.clone())).collect();
        artifacts.build_script_runs([("one".into(), units)].into(), [(package.into(), vec![out.clone()])].into());
        assert_eq!(artifacts.files.len(), expected.len(), "{case}");
        for path in expected {
            let producer = &artifacts.files[path].1;
            assert_eq!(producer.unit, first.unit, "{case}");
            assert_eq!(producer.also.len(), others, "{case}");
            if others == 1 { assert_eq!(producer.also[0].unit, second.unit, "{case}"); }
        }
    }
}
