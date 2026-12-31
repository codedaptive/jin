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
    assert_eq!(with_reads(|runner| runner.linked(&meta, &message, &units, false, &Default::default())),
        Ok((vec![], None)));
}
