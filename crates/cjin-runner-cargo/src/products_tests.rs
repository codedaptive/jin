// codechi:test zut
use super::*;
use crate::call_store::fixture::{with_reads, with_tracked_reads};

#[test]
fn stored() {
    let message = serde_json::json!({"package_id":"app", "target":{"kind":["bin"], "name":"tool"}});
    let producer = Producer::new("app", Path::new("/work"), &message, Path::new("target/tool"), Path::new("/work"), Path::new("/work/target")).unwrap();
    let lock = Row::new(WT, "Cargo.lock", "an older lock");
    let mut failures = Vec::new();
    for (case, reply, tracked, changed, expected) in [
        ("error", Err("read failed".into()), vec![], vec![], Ok(None)),
        ("absent", Ok(None), vec![], vec![], Ok(None)),
        ("empty rows", Ok(Some(vec![])), vec![], vec![], Ok(None)),
        ("unreadable row", Ok(Some(vec![Row::new(WT, "src/a.rs", "unreadable:")])), vec![], vec![],
            Err("stored build reads changed at src/a.rs".to_string())),
        ("settled, untracked row is stale", Ok(Some(vec![lock.clone()])), vec![], vec!["Cargo.lock"],
            Err("stored build reads changed at Cargo.lock".to_string())),
        ("settled, tracked row is current", Ok(Some(vec![lock.clone()])), vec!["Cargo.lock"], vec!["Cargo.lock"],
            Ok(Some(vec![lock]))),
        ("settled, tracked row with an unreadable hash is stale",
            Ok(Some(vec![Row::new(WT, "Cargo.lock", cjin_rows::UNREADABLE)])), vec!["Cargo.lock"], vec![],
            Err("stored build reads changed at Cargo.lock".to_string())),
    ] {
        let tracked = tracked.into_iter().map(String::from).collect();
        let actual = with_tracked_reads(reply, &tracked, &changed, |runner| producer.stored(runner, "hash"));
        if actual != expected { failures.push(format!("{case}: got {actual:?}, expected {expected:?}")); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn rows() {
    let message = serde_json::json!({"package_id":"lib", "target":{"kind":["lib"], "name":"lib"}});
    let producer = Producer::new("lib", Path::new("/work"), &message, Path::new("target/liblib.rlib"), Path::new("/work"), Path::new("/work/target")).unwrap();
    for (case, reply) in [("error", Err("read failed".into())), ("absent", Ok(None))] {
        assert_eq!(with_reads(reply, |runner| producer.rows(runner, "hash")),
            Err(ProducerError::Other("no stored build reads for these artifact bytes".into())), "{case}");
    }
}
