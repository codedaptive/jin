// codechi:test zut
use super::*;
use crate::call_store::fixture::with_reads;
use serde_json::json;

#[test]
fn linked() {
    let meta = json!({"target_directory":"/work/target", "resolve":{"nodes":[{"id":"app", "deps":[]}]}});
    let message = json!({"package_id":"app", "executable":"target/tool", "target":{"kind":["bin"]}});
    let units = [Compilation {
        message: message.clone(), package: "app".into(), image: "target/tool".into(),
        hash: "hash".into(), fresh: true,
    }];
    for (case, reply) in [("error", Err("read failed".into())), ("absent", Ok(None))] {
        assert_eq!(with_reads(reply, |runner| runner.linked(&meta, &message, &units, false)),
            Ok((vec![], None)), "{case}");
    }
    let unreadable = Row::new(cjin_rows::WT, "blocked\0parent/input", cjin_rows::UNREADABLE);
    assert_eq!(with_reads(Ok(Some(vec![unreadable])), |runner| runner.linked(&meta, &message, &units, false)),
        Ok((vec![], Some(BTreeSet::new()))));
}
