// codechi:test rit
//! The k13 review's Swift runner items, each met with one SwiftPM answer from the stand-in driver: what a test target
//! covers is SwiftPM's membership, and the failures a run stopped early said on its console are all kept.
use super::fake::{config, driver, tree, Answer};
use super::*;
use cjin_rows::Reason;
use cjin_runner_swift::Swift;
use std::fs;
use std::path::Path;

fn package(top: &Path, listed: bool, list: &str, run: &str, check: impl FnOnce(&Swift, &RunnerConfig)) {
    let tracked = tree(top, &[
        ("app/Package.swift", "// the package\n"),
        ("app/Sources/A/A.swift", "public func a() -> Int { 1 }\n"),
        ("app/Tests/ATests/Main/T.swift", "// codechi:test zut\n"),
    ]);
    let described = r#"{"dependencies": [], "products": [], "targets": [
        {"c99name": "ATests", "name": "ATests", "path": "Tests/ATests", "sources": ["Main/T.swift"], "target_dependencies": ["A"], "type": "test"},
        {"c99name": "A", "name": "A", "path": "Sources/A", "sources": ["A.swift"], "type": "library"}]}"#;
    let sources = if listed { r#", "sources": ["Main"]"# } else { "" };
    let dumped = format!(r#"{{"dependencies": [], "products": [], "targets": [
        {{"name": "ATests", "type": "test", "path": null, "exclude": []{sources}, "dependencies": [{{"byName": ["A", null]}}]}},
        {{"name": "A", "type": "regular", "path": null, "exclude": [], "dependencies": []}}]}}"#);
    let (program, _) = driver(top, &[Answer { root: "app", described: Some(described.into()), dumped: Some(dumped) }], list, run);
    let (runner_config, jin) = config(&["app"], &program);
    let state = top.join("state");
    let evaluator = Evaluator::new(top).excluding(state.clone()).set_up().unwrap();
    let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    let ting = ting_fake::Fake::default();
    tracer_fake::settle(top, Some(state.as_path()));
    check(&Swift::new(ctx, Some(&ting)), &runner_config);
}

#[test]
fn a_silent_single_run_is_gone_only_when_no_longer_listed() {
    let id = "r:app/Tests/ATests/Main/T.swift::ATests.ATests/testT";
    #[derive(Debug)]
    enum Expected { Unknown, Gone, Fatal }
    let bound = "echo 'swift test list was stopped at the bound --within gave this invocation' >&2\nexit 1\n";
    for (list, hook, run, expected) in [
        ("ATests.ATests/testT\n", None, "echo 'k13 last line marker'\nexit 3\n", Expected::Unknown),
        ("", None, "exit 3\n", Expected::Gone),
        ("", Some("exit 1\n"), "exit 3\n", Expected::Fatal),
        ("", Some(bound), "exit 3\n", Expected::Fatal),
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let top = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
        package(&top, false, list, run, |runner, config| {
            if let Some(hook) = hook {
                fs::write(top.join("fake-swift/list.sh"), hook).unwrap();
                tracer_fake::settle(&top, Some(top.join("state").as_path()));
            }
            match (expected, runner.run(&case("ATests/testT", config))) {
                (Expected::Unknown, Err(RunError { ending: Ending::Unknown { message, reason: Reason::Exit(3) }, .. })) => {
                    assert_eq!(message.lines().next(), Some(format!("unknown test {id}").as_str()));
                    assert_eq!(message.lines().last(), Some("k13 last line marker"), "{message}");
                }
                (Expected::Gone, Err(RunError { ending: Ending::Gone { message }, .. })) => assert!(message.contains(id), "{message}"),
                (Expected::Fatal, Err(RunError { ending: Ending::Fatal(message), .. })) => assert!(message.starts_with("1:"), "{message}"),
                other => panic!("listing {list:?}: {other:?}"),
            }
        });
    }
}

/// The test of ATests whose Swift id is `id`.
fn case(id: &str, runner: &RunnerConfig) -> TestCase {
    TestCase::parse(&format!("r:app/Tests/ATests/Main/T.swift::ATests.{id}"), runner).unwrap()
}

fn kept(run: &str, names: &[&str]) -> Vec<Option<TestRun>> {
    let tmp = tempfile::tempdir().unwrap();
    let top = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    let mut out = None;
    package(&top, false, "", &format!("{run}kill -9 $$\n"), |runner, config| {
        let cases: Vec<TestCase> = names.iter().map(|name| case(name, config)).collect();
        out = Some(match runner.run_file(&cases.iter().collect::<Vec<_>>()) {
            Ok(runs) if runs.len() == names.len() => runs.into_iter().map(Some).collect(),
            Err(RunError { ending: Ending::Partial, kept, .. }) => kept,
            other => panic!("the failure Swift Testing said was lost: {other:?}"),
        });
    });
    out.unwrap()
}

/// One console line of Swift Testing, as `echo` in the stand-in's run.
fn said(line: &str) -> String {
    format!("printf '%s\\n' '\u{100884}  {}'\n", line.replace('\'', "'\\''"))
}

#[test]
fn a_file_swiftpm_does_not_build_leaves_what_its_target_covers_as_it_was() {
    let tmp = tempfile::tempdir().unwrap();
    let top = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    let run = "echo \"Test Case '-[ATests.ATests testT]' started.\"\necho \"Test Case '-[ATests.ATests testT]' passed (0.001 seconds).\"\n";
    let covered = || {
        let mut members = Vec::new();
        package(&top, true, "", run, |runner, config| {
            let result = runner.run(&case("ATests/testT", config)).unwrap_or_else(|e| panic!("{e:?}"));
            members = result.group.expect("what the test target is built from").2;
        });
        members
    };
    let before = covered();
    fs::write(top.join("app/Tests/ATests/Draft.swift"), "func draft() {}\n").unwrap();
    fs::write(top.join("app/Tests/ATests/notes.md"), "notes\n").unwrap();
    assert_eq!(covered(), before, "a file SwiftPM does not build changed what its target covers");
    fs::write(top.join("app/Tests/ATests/Main/New.swift"), "func new() {}\n").unwrap();
    assert_ne!(covered(), before, "a source added where the target takes its sources left what it covers as it was");
}

/// k13 review, list two (ruling 73): a failure the console said for a test printed by its display name is that
/// test's, when it is the only test asked for whose function name the console never printed.
#[test]
fn a_failure_said_by_a_display_name_is_kept() {
    let run = [said("Test good() started."), said("Test \"Nice name\" started."), said("Test good() passed after 0.001 seconds."),
        said("Test \"Nice name\" recorded an issue at T.swift:7:34: Expectation failed: only_nice"),
        said("Test \"Nice name\" failed after 0.001 seconds with 1 issue.")].concat();
    let kept = kept(&run, &["nice()", "good()"]);
    let nice = kept[0].as_ref().unwrap_or_else(|| panic!("the display name's failure was lost: {kept:?}"));
    assert_eq!(nice.outcome, "fail", "{nice:?}");
    assert!(nice.output.contains("only_nice"), "{nice:?}");
    assert!(kept[1].is_none(), "a test the console said nothing against was kept: {kept:?}");
}

/// k13 review, list two (ruling 73): two suites each with a `bad()`, one failing: the console prints both as `bad()`,
/// so Jin cannot tell which failed. Neither passes; each keeps the failure, saying it cannot tell.
#[test]
fn a_failure_said_for_a_name_two_tests_share_passes_neither() {
    let run = [said("Test bad() started."), said("Test bad() started."), said("Test bad() passed after 0.001 seconds."),
        said("Test bad() recorded an issue at T.swift:5:31: Expectation failed: only_A"),
        said("Test bad() failed after 0.001 seconds with 1 issue.")].concat();
    let kept = kept(&run, &["A/bad()", "B/bad()"]);
    for (n, run) in kept.iter().enumerate() {
        let run = run.as_ref().unwrap_or_else(|| panic!("test {n} may have failed and was not kept: {kept:?}"));
        assert_ne!(run.outcome, "pass", "{run:?}");
        assert!(run.output.contains("only_A") && run.why.contains("cannot tell"), "{run:?}");
    }
}

/// k13 review, list two (ruling 73): a parameterised test's failure is kept when the console prints its end line with
/// its count of test cases and no issue line, and when it prints the test's name without its argument labels.
#[test]
fn a_parameterised_failure_said_without_its_full_name_is_kept() {
    let run = [said("Test up(by:) with 2 test cases failed after 0.001 seconds with 1 issue."),
        said("Test pair recorded an issue with 2 arguments n → 1, s → \"a\" at T.swift:9:65: only_pair")].concat();
    let kept = kept(&run, &["up(by:)", "pair(_:_:)"]);
    for (n, run) in kept.iter().enumerate() {
        let run = run.as_ref().unwrap_or_else(|| panic!("test {n}'s failure was lost: {kept:?}"));
        assert_eq!(run.outcome, "fail", "{run:?}");
    }
    assert!(kept[1].as_ref().is_some_and(|r| r.output.contains("only_pair")), "{kept:?}");
}

#[test]
fn swift_skip_does_not_explain_a_nonzero_exit() {
    for ending in ["", "exit 1\n"] {
        let tmp = tempfile::tempdir().unwrap();
        let top = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
        let run = format!(r#"echo "Test Case '-[ATests.ATests testA]' started."
echo "Test Case '-[ATests.ATests testA]' passed (0.001 seconds)."
echo "Test Case '-[ATests.ATests testS]' started."
echo "Test Case '-[ATests.ATests testS]' skipped (0.001 seconds)."
{ending}"#);
        package(&top, false, "", &run, |runner, config| {
            let result = runner.run_file(&[&case("ATests/testA", config), &case("ATests/testS", config)]);
            if ending.is_empty() {
                let runs = result.unwrap();
                assert_eq!(runs.iter().map(|r| r.outcome.as_str()).collect::<Vec<_>>(), ["pass", "skipped"]);
                assert!(runs[1].why.is_empty(), "{:?}", runs[1]);
                assert_eq!(runs[1].reason, Some(cjin_rows::Reason::Reported));
            } else {
                let error = result.unwrap_err();
                assert!(format!("{error:?}").contains("unknown test"), "{error:?}");
            }
        });
    }
    let tmp = tempfile::tempdir().unwrap();
    let top = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    let run = r#"echo "Test Case '-[ATests.ATests testS]' started."
echo "Test Case '-[ATests.ATests testS]' skipped (0.001 seconds)."
exit 1
"#;
    package(&top, false, "", run, |runner, config| {
        let alone = runner.run(&case("ATests/testS", config)).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!((alone.outcome.as_str(), &alone.reason), ("error", &Some(cjin_rows::Reason::Unclear)), "{alone:?}");
    });
}
