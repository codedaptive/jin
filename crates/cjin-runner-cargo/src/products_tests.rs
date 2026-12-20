// codechi:test zut
use super::*;
use crate::call_store::fixture::with_reads;

#[test]
fn new() {
    for (kind, name, path, expected) in [
        ("custom-build", "build-script-build", "/t/debug/build/one-0123456789abcdef/build-script-build",
            Some("/t/debug/build/one-0123456789abcdef/build_script_build-0123456789abcdef.d")),
        ("lib", "one", "/t/debug/deps/libone-0123456789abcdef.rlib", None),
    ] {
        let message = serde_json::json!({"package_id":"one", "target":{"kind":[kind], "name":name}});
        let producer = Producer::new("one", Path::new("/work"), &message, Path::new(path), Path::new("/work"), Path::new("/t"));
        match expected {
            Some(path) => assert_eq!(producer.info[0], Path::new(path), "{kind}"),
            None => assert!(!producer.info.iter().any(|p| p.to_string_lossy().contains("build_script_build")), "{kind}"),
        }
    }
}

#[test]
fn stored() {
    let message = serde_json::json!({"package_id":"app", "target":{"kind":["bin"], "name":"tool"}});
    let producer = Producer::new("app", Path::new("/work"), &message, Path::new("target/tool"), Path::new("/work"), Path::new("/work/target"));
    for (case, reply) in [
        ("error", Err("read failed".into())),
        ("absent", Ok(None)),
        ("empty rows", Ok(Some(vec![]))),
    ] {
        assert_eq!(with_reads(reply, |runner| producer.stored(runner, "hash")), Ok(None), "{case}");
    }
}

#[test]
fn rows() {
    let message = serde_json::json!({"package_id":"lib", "target":{"kind":["lib"], "name":"lib"}});
    let producer = Producer::new("lib", Path::new("/work"), &message, Path::new("target/liblib.rlib"), Path::new("/work"), Path::new("/work/target"));
    for (case, reply) in [("error", Err("read failed".into())), ("absent", Ok(None))] {
        assert_eq!(with_reads(reply, |runner| producer.rows(runner, "hash")),
            Err(ProducerError::Other("no stored build reads for these artifact bytes".into())), "{case}");
    }
}
