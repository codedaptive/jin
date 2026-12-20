// codechi:test zut
use crate::{Cargo, Execution};
use std::path::Path;

#[test]
fn a_successful_doc_listing_still_requires_verifiable_artifacts() {
    let tracer = tracer_fake::Fake::new([cjin_tracer::Traced {
        code: Some(0),
        output: "{\"reason\":\"compiler-artifact\",\"manifest_path\":\"/repo/Cargo.toml\",\"fresh\":true}\nexample: test\n".into(),
        ..Default::default()
    }]);
    let top = Path::new("/repo");
    let ctx = Execution {
        config: &Default::default(), tracked: &Default::default(), evaluator: &cjin_evaluator::Evaluator::new(top),
        state: Path::new("/repo/state"), tracer: &tracer, tools: None, events: None,
    };
    let store = store_memory::Memory::default();
    let runner = Cargo::new(ctx).with_build_reads(&store);
    let meta = serde_json::json!({"packages": [{"name": "sample", "manifest_path": "/repo/Cargo.toml"}]});
    let args = ["test", "--doc", "--message-format=json", "--", "--list"].map(String::from);
    let error = runner.build_once(top, &meta, &args, &["sample".into()], &[], &[], "listing-timeout").unwrap_err();
    assert!(error.contains("artifact"), "{error}");
}
