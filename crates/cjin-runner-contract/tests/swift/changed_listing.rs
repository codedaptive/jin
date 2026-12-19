// codechi:test rit
use super::fake::{config, driver, tree, Answer};
use super::*;

#[test]
fn listing_is_pending_when_a_built_source_changes_during_build() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let file = "app/Tests/T/T.swift";
    let visible = tree(&top, &[("app/Package.swift", "import PackageDescription\n"), (file, "import XCTest\n")]);
    let described = r#"{"dependencies":[],"products":[],"targets":[{"type":"test","name":"T","c99name":"T","path":"Tests/T","sources":["T.swift"]}]}"#;
    let dumped = r#"{"dependencies":[],"products":[],"targets":[{"name":"T","type":"test","path":"Tests/T","dependencies":[],"exclude":[]}]}"#;
    let (program, _) = driver(&top, &[Answer { root: "app", described: Some(described.into()), dumped: Some(dumped.into()) }], "T.T/testOne\n", "");
    fs::write(top.join("fake-swift/build.sh"), "printf 'import XCTest\nlet changed = 1\n' > Tests/T/T.swift\n").unwrap();
    let (config, jin) = config(&["app"], &program);
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone());
    let ctx = Execution { config: &jin, tracked: &visible, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None };
    let at = Declaration { path: file.into(), qualified: "T::testOne".into() };
    let ting = ting_fake::Fake { declarations: [("testOne".into(), vec![at])].into(), ..Default::default() };
    let runner = Swift::new(ctx, &visible, Some(&ting), 1);
    match runner.list(&config, "app") {
        Err(ListingError::Pending { message, tracer_fault: false, tests }) => {
            assert!(message.contains(file), "{message}");
            assert!(tests.is_empty(), "{tests:?}");
        }
        Err(other) => panic!("expected Pending, got {other:?}"),
        Ok(discovery) => panic!("expected Pending, got {:?}", discovery.tests),
    }
}
