// codechi:test rit
//! The k12 review's Swift runner items and ruling 82, each met with one SwiftPM answer from the stand-in driver.
use super::fake::{config, driver, tree, Answer};
use super::*;
use cjin_rows::RowSource;
use cjin_runner_swift::Swift;
use std::fs;

/// One XCTest test's lines as `swift test` prints them on Darwin: started, then `end` (`passed`, `failed`).
fn xctest(class: &str, test: &str, end: &str) -> String {
    format!("echo \"Test Case '-[{class} {test}]' started.\"\necho \"Test Case '-[{class} {test}]' {end} (0.001 seconds).\"\n")
}

/// Ruling 82 (trial 3, refusal 1): the package of a test is the one at its runner's root, never the nearest
/// `Package.swift`. The package at `app` declares its targets inside `app/packages/libs/L`, which holds a manifest of
/// its own that SwiftPM cannot read alone: the test is listed (as the procedure asks, for a folder inside the root),
/// built and run through `app`, and the nested manifest is never read.
#[test]
fn r82_a_test_is_listed_built_and_run_through_its_runner_roots_manifest_never_a_nested_one() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let visible = tree(&top, &[
        ("app/Package.swift", "// the package\n"),
        ("app/packages/libs/L/Package.swift", "// a package that does not build alone\n"),
        ("app/packages/libs/L/Sources/L/L.swift", "public func l() -> Int { 1 }\n"),
        ("app/packages/libs/L/Tests/LTests/LTests.swift", "// codechi:test zut\n"),
    ]);
    let described = r#"{"dependencies": [], "products": [], "targets": [
        {"c99name": "LTests", "name": "LTests", "path": "packages/libs/L/Tests/LTests", "sources": ["LTests.swift"], "target_dependencies": ["L"], "type": "test"},
        {"c99name": "L", "name": "L", "path": "packages/libs/L/Sources/L", "sources": ["L.swift"], "type": "library"}]}"#;
    let dumped = r#"{"dependencies": [], "products": [], "targets": [
        {"name": "LTests", "type": "test", "path": "packages/libs/L/Tests/LTests", "exclude": [], "dependencies": [{"byName": ["L", null]}]},
        {"name": "L", "type": "regular", "path": "packages/libs/L/Sources/L", "exclude": [], "dependencies": []}]}"#;
    let (program, log) = driver(&top, &[
        Answer { root: "app", described: Some(described.into()), dumped: Some(dumped.into()) },
        Answer { root: "app/packages/libs/L", described: None, dumped: None },
    ], "LTests.LTests/testL\n", &xctest("LTests.LTests", "testL", "passed"));
    let (runner_config, jin) = config(&["app"], &program);
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone());
    let ctx = Execution { config: &jin, tracked: &visible, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None };
    let at = vec![Declaration { path: "app/packages/libs/L/Tests/LTests/LTests.swift".into(), qualified: "LTests::testL".into() }];
    let ting = ting_fake::Fake { declarations: [("testL".to_string(), at)].into(), ..Default::default() };
    let runner = Swift::new(ctx, &visible, Some(&ting), 1);
    let id = "r:app/packages/libs/L/Tests/LTests/LTests.swift::LTests.LTests/testL";
    let narrowed = RunnerConfig { roots: vec!["app/packages/libs/L".into()], ..runner_config.clone() };
    let found = runner.list(&narrowed, "app/packages/libs/L").unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(found.tests, [id]);
    let case = TestCase::parse(id, &runner_config).unwrap();
    runner.prepare(&[(case.clone(), Vec::new())], 1).unwrap();
    assert_passed(&runner.run(&case).unwrap_or_else(|e| panic!("{e:?}: {}", fs::read_to_string(&log).unwrap_or_default())));
    let calls = fs::read_to_string(&log).unwrap();
    let nested = top.join("app/packages/libs/L").display().to_string();
    assert!(!calls.lines().any(|l| l.starts_with(&format!("{nested} "))), "the nested manifest was read: {calls}");
}

/// The package of the k12 membership and product cases: target A of `app` excludes `Notes` and uses product
/// `KitProduct` of the local package at `kitdir`, whose target is `KitCore`, named under the package's alias `Fancy`
/// (`.package(name: "Fancy", path: "../kitdir")`) with a module alias; ATests tests A. `run` runs the test.
fn aliased(top: &std::path::Path, run: &str) -> (String, std::path::PathBuf, std::collections::BTreeSet<String>) {
    let visible = tree(top, &[
        ("app/Package.swift", "// the package\n"),
        ("app/Sources/A/A.swift", "import AliasCore\n"),
        ("app/Sources/A/Notes/n.txt", "notes\n"),
        ("app/Tests/ATests/ATests.swift", "// codechi:test zut\n"),
        ("kitdir/Package.swift", "// the kit\n"),
        ("kitdir/Sources/KitCore/K.swift", "public func k() -> Int { 1 }\n"),
    ]);
    let kit = top.join("kitdir").display().to_string();
    let described = format!(r#"{{"dependencies": [{{"identity": "kitdir", "path": "{kit}", "type": "fileSystem"}}], "products": [], "targets": [
        {{"c99name": "ATests", "name": "ATests", "path": "Tests/ATests", "sources": ["ATests.swift"], "target_dependencies": ["A"], "type": "test"}},
        {{"c99name": "A", "name": "A", "path": "Sources/A", "sources": ["A.swift"], "product_dependencies": ["KitProduct"], "type": "library"}}]}}"#);
    let dumped = format!(r#"{{"dependencies": [{{"fileSystem": [{{"identity": "kitdir", "nameForTargetDependencyResolutionOnly": "Fancy", "path": "{kit}"}}]}}],
        "products": [], "targets": [
        {{"name": "ATests", "type": "test", "path": null, "exclude": [], "dependencies": [{{"byName": ["A", null]}}]}},
        {{"name": "A", "type": "regular", "path": null, "exclude": ["Notes"], "dependencies": [{{"product": ["KitProduct", "Fancy", {{"KitCore": "AliasCore"}}, null]}}]}}]}}"#);
    let kit_described = r#"{"dependencies": [], "products": [{"name": "KitProduct", "targets": ["KitCore"]}], "targets": [
        {"c99name": "KitCore", "name": "KitCore", "path": "Sources/KitCore", "sources": ["K.swift"], "type": "library"}]}"#;
    let kit_dumped = r#"{"dependencies": [], "products": [{"name": "KitProduct", "targets": ["KitCore"]}], "targets": [
        {"name": "KitCore", "type": "regular", "path": null, "exclude": [], "dependencies": []}]}"#;
    let (program, log) = driver(top, &[
        Answer { root: "app", described: Some(described), dumped: Some(dumped) },
        Answer { root: "kitdir", described: Some(kit_described.into()), dumped: Some(kit_dumped.into()) },
    ], "ATests.ATests/testA\n", run);
    (program, log, visible)
}

/// k12 review, list one and list two: what a test target is built from leaves out what its targets exclude (a file
/// added there picks nothing), and takes a product named under its package's alias, with a module alias, whose name
/// is not its target's, from the package that exports it.
#[test]
fn what_a_swift_target_is_built_from_leaves_out_what_it_excludes_and_follows_product_aliases() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let (program, _, visible) = aliased(&top, &xctest("ATests.ATests", "testA", "passed"));
    let (runner_config, jin) = config(&["app"], &program);
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone());
    let ctx = Execution { config: &jin, tracked: &visible, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None };
    let ting = ting_fake::Fake::default();
    let runner = Swift::new(ctx, &visible, Some(&ting), 1);
    let case = TestCase::parse("r:app/Tests/ATests/ATests.swift::ATests.ATests/testA", &runner_config).unwrap();
    let result = runner.run(&case).unwrap_or_else(|e| panic!("{e:?}"));
    assert_passed(&result);
    let (_, _, members) = result.group.clone().expect("the files the test target is built from");
    let names: Vec<&str> = members.iter().map(|r| r.name.as_str()).collect();
    assert!(names.contains(&"kitdir/Sources/KitCore/K.swift"), "the aliased product is not covered: {names:?}");
    assert!(!names.iter().any(|n| n.starts_with("app/Sources/A/Notes")), "what A excludes is covered: {names:?}");
    assert!(names.contains(&"app/Sources/A"), "A's folder's names are not covered: {names:?}");
}

/// k12 review, list two (ruling 73): a Swift Testing failure the run said on its console before it was killed (its
/// xUnit file never written) is kept in its place; the test with no end runs again alone.
#[test]
fn a_swift_testing_failure_said_before_the_run_was_killed_is_kept() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let run = "echo '\u{100784}  Test bad() started.'\necho '\u{100784}  Test gone() started.'\n\
        echo '\u{100884}  Test bad() recorded an issue at ATests.swift:3:20: Expectation failed: only_bad'\n\
        echo '\u{100884}  Test bad() failed after 0.001 seconds with 1 issue.'\nkill -9 $$\n";
    let (program, _, visible) = aliased(&top, run);
    let (runner_config, jin) = config(&["app"], &program);
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone());
    let ctx = Execution { config: &jin, tracked: &visible, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None };
    let ting = ting_fake::Fake::default();
    let runner = Swift::new(ctx, &visible, Some(&ting), 1);
    let case = |name: &str| TestCase::parse(&format!("r:app/Tests/ATests/ATests.swift::ATests.{name}()"), &runner_config).unwrap();
    let (bad, gone) = (case("bad"), case("gone"));
    match runner.run_file(&[&bad, &gone]) {
        Err(RunError::Partial(kept)) => {
            assert_eq!(kept[0].as_ref().map(|r| r.outcome.as_str()), Some("fail"), "{kept:?}");
            assert!(kept[0].as_ref().is_some_and(|r| r.output.contains("only_bad")), "{kept:?}");
            assert!(kept[1].is_none(), "{kept:?}");
        }
        other => panic!("the failure Swift Testing said was lost: {other:?}"),
    }
}

/// k12 review, list two (ruling 73): a failure XCTest reported is kept though a file the test target is built from
/// changed while the run went on; it stands for the code that was built, so the change makes it stale.
#[test]
fn a_swift_failure_is_kept_for_the_code_built_when_a_source_changes_during_the_run() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let source = top.join("app/Sources/A/A.swift");
    let run = format!("echo '// later' >> '{}'\n{}exit 1\n", source.display(), xctest("ATests.ATests", "testA", "failed"));
    let (program, _, visible) = aliased(&top, &run);
    let (runner_config, jin) = config(&["app"], &program);
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone());
    let ctx = Execution { config: &jin, tracked: &visible, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None };
    let ting = ting_fake::Fake::default();
    let runner = Swift::new(ctx, &visible, Some(&ting), 1);
    let case = TestCase::parse("r:app/Tests/ATests/ATests.swift::ATests.ATests/testA", &runner_config).unwrap();
    let before = evaluator.now(cjin_rows::WT, "app/Sources/A/A.swift");
    match runner.run_file(&[&case]) {
        Err(RunError::Partial(kept)) => {
            let failed = kept[0].as_ref().unwrap_or_else(|| panic!("{kept:?}"));
            assert_eq!(failed.outcome, "fail", "{failed:?}");
            let (_, _, members) = failed.group.clone().expect("what the failure was built from");
            assert!(members.contains(&before), "the failure does not stand for the code that was built: {members:?}");
        }
        other => panic!("the failure XCTest reported was lost: {other:?}"),
    }
}

#[test]
fn an_untraced_swift_run_is_pending_when_a_declared_outside_file_it_is_built_from_changes() {
    let mut wrong = Vec::new();
    for (label, declared, file, change, pending) in [
        ("declared source edited", "../ext", "Sources/KitCore/K.swift", "echo '// later' >>", true),
        ("declared source removed", "../ext", "Sources/KitCore/K.swift", "rm", true),
        ("declared Package.resolved edited", "../ext/Package.resolved", "Package.resolved", "echo '// later' >>", true),
        ("declared source unchanged", "../ext", "Sources/KitCore/K.swift", "true", false),
        ("undeclared source edited", "../elsewhere", "Sources/KitCore/K.swift", "echo '// later' >>", false),
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().canonicalize().unwrap();
        let (top, ext) = (base.join("repo"), base.join("ext"));
        let visible = tree(&top, &[
            ("app/Package.swift", "// the package\n"),
            ("app/Sources/A/A.swift", "import KitCore\n"),
            ("app/Tests/ATests/ATests.swift", "// codechi:test zut\n"),
        ]);
        tree(&ext, &[
            ("Package.swift", "// the kit\n"),
            ("Package.resolved", "{\"pins\": [], \"version\": 2}\n"),
            ("Sources/KitCore/K.swift", "public func k() -> Int { 1 }\n"),
        ]);
        let kit = ext.display().to_string();
        let described = format!(r#"{{"dependencies": [{{"identity": "ext", "path": "{kit}", "type": "fileSystem"}}], "products": [], "targets": [
            {{"c99name": "ATests", "name": "ATests", "path": "Tests/ATests", "sources": ["ATests.swift"], "target_dependencies": ["A"], "type": "test"}},
            {{"c99name": "A", "name": "A", "path": "Sources/A", "sources": ["A.swift"], "product_dependencies": ["KitProduct"], "type": "library"}}]}}"#);
        let dumped = format!(r#"{{"dependencies": [{{"fileSystem": [{{"identity": "ext", "path": "{kit}"}}]}}], "products": [], "targets": [
            {{"name": "ATests", "type": "test", "path": null, "exclude": [], "dependencies": [{{"byName": ["A", null]}}]}},
            {{"name": "A", "type": "regular", "path": null, "exclude": [], "dependencies": [{{"product": ["KitProduct", "ext", null, null]}}]}}]}}"#);
        let kit_described = r#"{"dependencies": [], "products": [{"name": "KitProduct", "targets": ["KitCore"]}], "targets": [
            {"c99name": "KitCore", "name": "KitCore", "path": "Sources/KitCore", "sources": ["K.swift"], "type": "library"}]}"#;
        let kit_dumped = r#"{"dependencies": [], "products": [{"name": "KitProduct", "targets": ["KitCore"]}], "targets": [
            {"name": "KitCore", "type": "regular", "path": null, "exclude": [], "dependencies": []}]}"#;
        let run = format!("{change} '{}'\n{}exit 0\n", ext.join(file).display(), xctest("ATests.ATests", "testA", "passed"));
        let (program, _) = driver(&top, &[
            Answer { root: "app", described: Some(described), dumped: Some(dumped) },
            Answer { root: &kit, described: Some(kit_described.into()), dumped: Some(kit_dumped.into()) },
        ], "ATests.ATests/testA\n", &run);
        let (runner_config, jin) = config(&["app"], &program);
        let state = top.join("state");
        let evaluator = Evaluator::new(&top).excluding(state.clone()).with_outside(&[declared.to_string()]);
        let ctx = Execution { config: &jin, tracked: &visible, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None };
        let ting = ting_fake::Fake::default();
        let runner = Swift::new(ctx, &visible, Some(&ting), 1);
        let case = TestCase::parse("r:app/Tests/ATests/ATests.swift::ATests.ATests/testA", &runner_config).unwrap();
        match (pending, runner.run_file(&[&case])) {
            (true, Err(RunError::Pending { tree_changed: true, retry_on_change: None, .. })) => {}
            (false, Ok(runs)) if runs.len() == 1 && runs[0].outcome == "pass" => {}
            (_, other) => wrong.push(format!("{label}: {other:?}")),
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
