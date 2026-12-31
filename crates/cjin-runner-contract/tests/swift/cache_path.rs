// codechi:test zit
use super::fake::{config, driver, tree, Answer};
use super::*;
use cjin_runner_swift::Swift;
use std::fs;

#[test]
fn two_folders_pass_one_cache_path_under_the_state_that_outlives_the_run() {
    let tmp = tempfile::tempdir().unwrap();
    let base = tmp.path().canonicalize().unwrap();
    let state = base.join("state");
    let mut shared = None;
    for folder in ["a", "b"] {
        let top = base.join(folder);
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
        let (runner_config, jin) = config(&["app"], &program);
        let evaluator = Evaluator::new(&top).excluding(state.clone());
        let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &Procio, events: None };
        let at = vec![Declaration { path: "app/Tests/ATests/ATests.swift".into(), qualified: "ATests::testA".into() }];
        let ting = ting_fake::Fake { declarations: [("testA".to_string(), at)].into(), ..Default::default() };
        let runner = Swift::new(ctx, Some(&ting), 1);
        let id = "r:app/Tests/ATests/ATests.swift::ATests.ATests/testA";
        let found = runner.list(&crate::listing_call(&runner_config, "app")).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(found.tests, [id]);
        let case = TestCase::parse(id, &runner_config).unwrap();
        runner.prepare(&[(case.clone(), Vec::new())], 1).unwrap();
        assert_passed(&runner.run(&case).unwrap_or_else(|e| panic!("{e:?}: {}", fs::read_to_string(&log).unwrap_or_default())));
        drop(runner);

        let calls = fs::read_to_string(&log).unwrap();
        let builds: Vec<Vec<&str>> = calls.lines().map(|line| line.split_whitespace().collect::<Vec<_>>())
            .filter(|words| words.get(1) == Some(&"build")).collect();
        assert_eq!(builds.len(), 1, "{calls}");
        assert!(!builds[0].iter().any(|word| word.starts_with("--jobs") || word.starts_with("-j")), "prove's --jobs 1 reached swift build: {calls}");
        let mut folder_cache = None;
        for line in calls.lines() {
            let words: Vec<_> = line.split_whitespace().collect();
            let cache = words.iter().position(|word| *word == "--cache-path")
                .and_then(|position| words.get(position + 1))
                .unwrap_or_else(|| panic!("missing --cache-path <path>: {calls}"));
            let cache = std::path::PathBuf::from(cache);
            assert_eq!(cache, state.join("swift").join("packages"), "{calls}");
            assert!(cache.is_dir(), "cache path did not survive runner drop: {cache:?}: {calls}");
            if let Some(previous) = &folder_cache {
                assert_eq!(&cache, previous, "different cache paths in one folder: {calls}");
            }
            folder_cache = Some(cache);
        }
        let cache = folder_cache.unwrap_or_else(|| panic!("no Swift calls: {calls}"));
        if let Some(previous) = &shared {
            assert_eq!(&cache, previous, "different cache paths across folders: {calls}");
        }
        shared = Some(cache);
    }
}
