// codechi:test rit
use super::fake::{config, driver, tree, Answer};
use super::*;
use std::path::Path;

const PLANNING: &str = "app: its tests need a build, and a call that writes nothing builds nothing. Next: cjin prove.";
const TEST: &str = "app/Tests/LTests/LTests.swift";

fn check_swift_versions(version: Option<&str>, expected: Option<&[(&str, &str)]>) {
    let tmp = tempfile::tempdir().unwrap();
    let top = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    let visible = tree(&top, &[
        ("app/Package.swift", "package\n"),
        ("app/Sources/L/L.swift", "public func l() -> Int { 1 }\n"),
        (TEST, "test\n"),
    ]);
    let described = r#"{"dependencies": [], "products": [], "targets": [
        {"c99name": "LTests", "name": "LTests", "path": "Tests/LTests", "sources": ["LTests.swift"], "target_dependencies": ["L"], "type": "test"},
        {"c99name": "L", "name": "L", "path": "Sources/L", "sources": ["L.swift"], "type": "library"}]}"#;
    let dumped = r#"{"dependencies": [], "products": [], "targets": [
        {"name": "LTests", "type": "test", "path": "Tests/LTests", "exclude": [], "dependencies": [{"byName": ["L", null]}]},
        {"name": "L", "type": "regular", "path": "Sources/L", "exclude": [], "dependencies": []}]}"#;
    let run = "echo \"Test Case '-[LTests.LTests testL]' started.\"\necho \"Test Case '-[LTests.LTests testL]' passed (0.001 seconds).\"\n";
    let (program, log) = driver(&top, &[Answer { root: "app", described: Some(described.into()), dumped: Some(dumped.into()) }], "LTests.LTests/testL\n", run);
    let answer = top.join("fake-swift/version");
    match version {
        Some(text) => fs::write(answer, text).unwrap(),
        None => fs::remove_file(answer).unwrap(),
    }
    let (runner_config, jin) = config(&["app"], &program);
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone()).set_up().unwrap();
    let ctx = Execution { config: &jin, tracked: &visible, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    let at = vec![Declaration { path: TEST.into(), qualified: "LTests::testL".into() }];
    let ting = ting_fake::Fake { declarations: [("testL".to_string(), at)].into(), ..Default::default() };
    tracer_fake::settle(&top, Some(state.as_path()));
    let runner = Swift::new(ctx, Some(&ting));
    let case = TestCase::parse(&format!("r:{TEST}::LTests.LTests/testL"), &runner_config).unwrap();
    assert_eq!(runner.root_of(&runner_config, &case), Some("app".into()));
    let (top_config, top_jin) = config(&["."], &program);
    let at_top = Swift::new(Execution { config: &top_jin, ..ctx }, Some(&ting));
    assert_eq!(at_top.root_of(&top_config, &case), Some(".".into()));
    let (listed, prepared, ran) = crate::versions::check_versions(&runner, &runner_config, Path::new("app"), || (
        runner.list(&runner_config, "app"), runner.prepare(&[(case.clone(), Vec::new())]), runner.run(&case),
    ), expected);
    let calls = fs::read_to_string(&log).unwrap();
    let questions: Vec<&str> = calls.lines().filter(|line| line.ends_with(" --version")).collect();
    assert_eq!(questions, [format!("{}/app --version", top.display())], "{calls}");
    if version.is_none() {
        let Err(ListingError::Pending { message, faults, stop: None, unkept: None, tracer_reason: None, .. }) = listed else {
            panic!("the listing did not stop at the tool fault: {calls}")
        };
        let [met]: [_; 1] = faults.try_into().unwrap();
        assert_eq!(message, met.cause);
        assert_eq!(met.cause, "swift: swift --version: app: exited with 1: missing toolchain");
        assert_eq!(met.fault.reason, "tool-failed");
        assert_eq!(met.fault.slower_path, "swift --version run by hand until it answers, then the same command");
        let expected = RunError::from(Ending::Fatal(met.cause.clone())).with_fault(Some(met));
        assert_eq!(prepared, Err(expected.clone()));
        assert_eq!(ran.unwrap_err(), expected);
        assert!(!calls.contains(" build "), "{calls}");
        return;
    }
    listed.unwrap_or_else(|e| panic!("{e:?}"));
    prepared.unwrap();
    assert_passed(&ran.unwrap());
    assert!(calls.find(" --version").unwrap() < calls.find(" build ").unwrap(), "{calls}");
    fs::write(top.join(TEST), "changed test\n").unwrap();
    ctx.evaluator.forget();
    tracer_fake::settle(&top, Some(state.as_path()));
    assert_eq!(runner.builds_from(&case, TEST), Some(true));
    assert_passed(&runner.run(&case).unwrap());
    let calls = fs::read_to_string(&log).unwrap();
    let count = |command: &str| calls.lines().filter(|line| line.contains(command)).count();
    assert_eq!((count(" build --build-tests"), count(" --version")), (2, 1), "{calls}");
    drop(runner);
    let planning = Swift::new(ctx, Some(&ting)).planning();
    assert_eq!(planning.builds_from(&case, "app/Sources/L/L.swift"), Some(true));
    let Err(ListingError::Pending { message, tracer_reason: None, .. }) = planning.list(&runner_config, "app") else {
        panic!("a planning listing built")
    };
    assert!(message.contains("app") && message.contains("Next: cjin prove"), "{message}");
    assert_eq!(planning.prepare(&[(case.clone(), Vec::new())]), Err(RunError::from(Ending::Fatal(PLANNING.into()))));
    assert_eq!(planning.run(&case).unwrap_err(), RunError::from(Ending::Fatal(format!("4:{PLANNING}"))));
    assert_eq!(planning.tool_versions(&runner_config, Path::new("app")), None);
    assert_eq!(fs::read_to_string(&log).unwrap(), calls);
}

#[test]
fn swift_reads_its_version_from_the_root_before_the_build() {
    check_swift_versions(
        Some("swift-driver version: 1.115 Apple Swift version 6.0.3 (swiftlang-6.0.3.1.10 clang-1600.0.30.1)\nTarget: arm64-apple-macosx15.0\n"),
        Some(&[("swift", "6.0.3 (swiftlang-6.0.3.1.10 clang-1600.0.30.1)")]),
    );
}

#[test]
fn an_unreadable_swift_version_does_not_fail_the_run() {
    check_swift_versions(Some("garbage\n"), None);
}

#[test]
fn a_swift_version_question_without_an_answer_is_a_tool_fault_and_skips_the_build() {
    check_swift_versions(None, None);
}
