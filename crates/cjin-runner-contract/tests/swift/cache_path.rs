// codechi:test zit
use super::fake::{config, driver, tree, Answer};
use super::*;

const FETCH: &str = "prev=\nfor arg in \"$@\"; do\n  if [ \"$prev\" = --cache-path ]; then mkdir -p \"$arg\" && echo fetched > \"$arg/fetched\"; fi\n  prev=\"$arg\"\ndone\n";

#[test]
fn two_folders_pass_one_cache_path_under_the_state_that_outlives_the_run() {
    let tmp = tempfile::tempdir().unwrap();
    let base = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    let state = base.join("state");
    let want = state.join("swift").join("package-cache");
    for folder in ["a", "b"] {
        let top = base.join(folder);
        let _ = fs::remove_file(want.join("fetched"));
        let tracked = tree(&top, &[
            ("app/Package.swift", "package\n"),
            ("app/Sources/A/A.swift", "public func a() -> Int { 1 }\n"),
            ("app/Tests/ATests/ATests.swift", "import XCTest\nfinal class ATests: XCTestCase { func testA() {} }\n"),
        ]);
        let described = r#"{"dependencies": [], "products": [], "targets": [
            {"c99name": "ATests", "name": "ATests", "path": "Tests/ATests", "sources": ["ATests.swift"], "target_dependencies": ["A"], "type": "test"},
            {"c99name": "A", "name": "A", "path": "Sources/A", "sources": ["A.swift"], "type": "library"}]}"#;
        let dumped = r#"{"dependencies": [], "products": [], "targets": [
            {"name": "ATests", "type": "test", "path": "Tests/ATests", "exclude": [], "dependencies": [{"byName": ["A", null]}]},
            {"name": "A", "type": "regular", "path": "Sources/A", "exclude": [], "dependencies": []}]}"#;
        let run = "echo \"Test Case '-[ATests.ATests testA]' started.\"\necho \"Test Case '-[ATests.ATests testA]' passed (0.001 seconds).\"\n";
        let (program, log) = driver(&top, &[
            Answer { root: "app", described: Some(described.into()), dumped: Some(dumped.into()) },
        ], "ATests.ATests/testA\n", run);
        fs::write(top.join("fake-swift/build.sh"), FETCH).unwrap();
        tracer_fake::settle(&top, Some(state.as_path()));
        let (runner_config, jin) = config(&["app"], &program);
        let evaluator = Evaluator::new(&top).excluding(state.clone()).set_up().unwrap();
        let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
        let at = vec![Declaration { path: "app/Tests/ATests/ATests.swift".into(), qualified: "ATests::testA".into() }];
        let ting = ting_fake::Fake { declarations: [("testA".to_string(), at)].into(), ..Default::default() };
        let runner = Swift::new(ctx, Some(&ting));
        let id = "r:app/Tests/ATests/ATests.swift::ATests.ATests/testA";
        let found = runner.list(&runner_config, "app").unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(found.tests, [id]);
        let case = TestCase::parse(id, &runner_config).unwrap();
        runner.prepare(&[(case.clone(), Vec::new())]).unwrap();
        assert_passed(&runner.run(&case).unwrap_or_else(|e| panic!("{e:?}: {}", fs::read_to_string(&log).unwrap_or_default())));
        drop(runner);

        let calls = fs::read_to_string(&log).unwrap();
        let builds = calls.lines().filter(|line| line.split_whitespace().nth(1) == Some("build")).count();
        assert_eq!(builds, 1, "{calls}");
        assert!(want.join("fetched").is_file(), "what SwiftPM fetched did not outlive the runner: {want:?}: {calls}");
    }
}
