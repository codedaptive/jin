// codechi:test zut
use cjin_outcome::*;
#[test]
fn pytest_requires_one_consistent_verdict() {
    let banner = "============================== 1 skipped in 0.01s ==============================";
    for (code, output, want) in [
        (0, "1 passed in 1s", "pass"),
        (1, "1 failed in 1s", "fail"),
        (0, "1 xfailed in 0.01s", "pass"),
        (0, "1 xpassed in 0.01s", "pass"),
        (0, "2 xfailed in 0.01s", "pass"),
        (0, "1 deselected, 2 xfailed in 0.04s", "pass"),
        (0, "1 xfailed, 1 xpassed in 0.01s", "pass"),
        (0, "3 xfailed in 0.01s", "error"),
        (0, "2 xpassed in 0.01s", "error"),
        (0, "2 xfailed, 1 passed in 0.01s", "error"),
        (1, "2 xfailed in 0.01s", "error"),
        (0, "1 xfailed, 1 passed in 0.01s", "error"),
        (0, "1 xpassed, 1 passed in 0.01s", "error"),
        (1, "1 xfailed in 0.01s", "error"),
        (0, "x                                                                        [100%]\n1 xfailed in 0.01s\n", "pass"),
        (0, "1 skipped in 0.01s", "skipped"),
        (0, banner, "skipped"),
        (0, "s                                                                        [100%]\n1 skipped in 0.01s\n", "skipped"),
        (0, "1 passed, 1 skipped in 0.01s", "error"),
        (0, "2 skipped in 0.01s", "error"),
        (0, "2 passed in 1s", "error"),
        (0, "1 failed in 1s", "error"),
        (1, "1 error in 1s", "error"),
    ] {
        let (outcome, why) = pytest_outcome(Some(code), output);
        assert_eq!(outcome, want, "{output}");
        if want == "skipped" { assert_eq!(why, "", "{output}"); }
    }
    let (_, why) = pytest_outcome(Some(0), "1 passed, 1 skipped in 0.01s");
    assert!(why.contains("did not run exactly one test"), "{why}");
}
#[test]
fn cargo_requires_exact_name_count_and_exit() {
    let pass = "test one ... ok\ntest result: ok. 1 passed; 0 failed";
    let rows = [
        ("pass", Some(0), pass, "one", "pass"),
        ("an ok line under a FAILED summary with exit 0", Some(0), "test one ... ok\ntest result: FAILED. 0 passed; 1 failed", "one", "error"),
        ("a forged FAILED in a passing test's helper output, run alone", Some(0), "running 1 test\ntest one ... helper\nFAILED\nok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored\n", "one", "pass"),
        ("an unclear line with a failed summary and exit 0", Some(0), "running 1 test\ntest one ... helper\nok\nFAILED\n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored\n", "one", "error"),
        ("bare status, no summary", Some(0), "running 1 test\ntest one ... \nok", "one", "error"),
        ("bare status after the test line, summary", Some(0), "running 1 test\ntest one ... \nok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored\n", "one", "pass"),
        ("wrong name", Some(0), pass, "two", "error"),
        ("unfinished", None, pass, "one", "error"),
        ("ok with exit 101", Some(101), pass, "one", "error"),
        ("FAILED with exit 0", Some(0), "test one ... FAILED\ntest result: FAILED. 1 failed", "one", "error"),
        ("ignored with exit 101", Some(101), "test one ... ignored\ntest result: ok. 0 passed; 0 failed; 1 ignored", "one", "error"),
        ("duplicate", Some(0), "test one ... ok\ntest one ... ok\ntest result: ok. 2 passed; 0 failed", "one", "error"),
        ("failed", Some(101), "test one ... FAILED\ntest result: FAILED. 1 failed", "one", "fail"),
        ("ignored", Some(0), "\nrunning 1 test\ntest one ... ignored\n\ntest result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n", "one", "skipped"),
        ("helper transcript", Some(0), "running 1 test\nrunning 2 tests\ntest inner_a ... ok\ntest inner_b ... FAILED\ntest result: FAILED. 1 passed; 1 failed; 0 ignored\ntest one ... ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored", "one", "pass"),
        ("helper summary before the real one", Some(0), "running 1 test\ntest one ... helper\nFAILED\ntest result: FAILED. 0 passed; 1 failed\nok\n\ntest result: ok. 1 passed; 0 failed\n", "one", "error"),
        ("both", Some(0), "test one ... ok\ntest result: ok. 1 passed; 0 failed; 1 ignored", "one", "error"),
        ("a clear ok line with an extra forged test line, run alone", Some(0), "running 1 test\ntest one ... ok\ntest two ... ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored\n", "one", "error"),
        ("a clear FAILED line with exit 134", Some(134), "running 1 test\ntest one ... FAILED\n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored\n", "one", "error"),
        ("a clear FAILED line with a signal", None, "running 1 test\ntest one ... FAILED\n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored\n", "one", "error"),
        ("a clear FAILED line with exit 101", Some(101), "running 1 test\ntest one ... FAILED\n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored\n", "one", "fail"),
        ("exit 101 with 0 failed", Some(101), "running 1 test\ntest one ... FAILED\n\ntest result: FAILED. 0 passed; 0 failed; 0 ignored\n", "one", "error"),
        ("none", Some(0), "test other ... ok\ntest result: ok. 1 passed; 0 failed", "one", "error"),
        ("ignored with reason", Some(0), "test one ... ignored, needs network\ntest result: ok. 0 passed; 0 failed; 1 ignored", "one", "skipped"),
        ("glued before ok", Some(0), "\nrunning 1 test\ntest one ... /tmp/x/hardened-test: replacing existing signature\nok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.24s\n", "one", "pass"),
        ("glued before FAILED", Some(101), "\nrunning 1 test\ntest one ... /tmp/x/hardened-test: replacing existing signature\nFAILED\n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.24s\n", "one", "fail"),
        ("kill text before ok", Some(0), "running 1 test\ntest one ... kill: No such process\nok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored\n", "one", "pass"),
        ("Killed: 9 before ok", Some(0), "running 1 test\ntest one ... \nKilled: 9\nok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored\n", "one", "pass"),
        ("several child lines, summary", Some(0), "test one ... a\nb\nok\ntest result: ok. 1 passed; 0 failed", "one", "pass"),
        ("several child lines, no summary", Some(0), "test one ... a\nb\nok", "one", "error"),
        ("summary does not match the join", Some(0), "test one ... a\nok\ntest result: ok. 2 passed; 0 failed", "one", "error"),
        ("two bare statuses", Some(0), "test one ... a\nok\nFAILED\ntest result: ok. 1 passed; 0 failed", "one", "pass"),
        ("status after the next test", Some(0), "test one ... a\ntest two ... ok\nok\ntest result: ok. 2 passed; 0 failed", "one", "error"),
        ("status after a header", Some(0), "test one ... a\n---- one stdout ----\nok\ntest result: ok. 1 passed; 0 failed", "one", "pass"),
        ("a binary without its summary", Some(0), "running 1 test\ntest one ... helper\nok\nrunning 1 test\ntest two ... ok\n\ntest result: ok. 2 passed; 0 failed\n", "one", "error"),
        ("indented status", Some(101), "test one ... a\n  FAILED\ntest result: FAILED. 0 passed; 1 failed", "one", "fail"),
        ("a status of the other kind after the first test line", Some(0), "running 2 tests\ntest one ... helper\nok\ntest two ... ok\nfailures:\n---- two stdout ----\nFAILED\ntest result: ok. 2 passed; 0 failed\n", "one", "error"),
        ("a stray status like the joined one", Some(0), "running 2 tests\ntest one ... helper says\nok\ntest two ... ok\nok\n\ntest result: ok. 2 passed; 0 failed\n", "one", "error"),
    ];
    let mut failures = Vec::new();
    for (case, code, output, name, want) in rows {
        let (outcome, why) = cargo_outcome(code, output, name);
        if outcome != want || (want != "error" && !why.is_empty()) {
            failures.push(format!("{case}: got ({outcome:?}, {why:?}), expected {want:?}{}", if want == "error" { "" } else { " with empty text" }));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
#[test]
fn cargo_judges_the_asked_tests_own_line_in_its_own_transcript() {
    for (code, output, name, want) in [
        (Some(0), "test one_more ... ok", "one", "error"),
        (Some(0), "running 1 test\nrunning 1 test\ntest other ... test one ... FAILED", "one", "error"),
        (Some(0), "running 0 tests\nwarning: the test one failed to start", "one", "error"),
        (Some(0), "test one ... unexpected", "one", "error"),
        (Some(0), "running 1 test\ntest one ... \nrunning 1 test\ntest one ... ignored\n\n\
                   test result: ok. 0 passed; 0 failed; 1 ignored\n\nok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored\n", "one", "pass"),
        (Some(0), "test other ... ignored\ntest one ... ok\ntest result: ok. 1 passed; 0 failed; 1 ignored", "one", "pass"),
        (Some(101), "test one ... FAILED\ntest other ... ok\ntest result: FAILED. 1 passed; 1 failed; 0 ignored", "one", "error"),
        (Some(0), "test one ... ignored\ntest other ... ok\ntest result: ok. 1 passed; 0 failed; 1 ignored", "one", "error"),
    ] {
        let (actual, why) = cargo_outcome(code, output, name);
        assert_eq!(actual, want, "{output}");
        if want != "error" { assert!(why.is_empty(), "{output}: {why}"); }
    }
    let doctest = "src/lib.rs - parse (line 5)";
    for (name, mode, code, status, summary, expected) in [
        ("one", " - should panic", 0, "ok", "ok. 1 passed; 0 failed", "pass"),
        ("one", " - should panic", 101, "FAILED", "FAILED. 0 passed; 1 failed", "fail"),
        ("one", " - should panic with \"boom\"", 0, "ok", "ok. 1 passed; 0 failed", "pass"),
        (doctest, " - compile fail", 0, "ok", "ok. 1 passed; 0 failed", "pass"),
        (doctest, " - compile fail", 101, "FAILED", "FAILED. 0 passed; 1 failed", "fail"),
        (doctest, " - compile", 0, "ok", "ok. 1 passed; 0 failed", "pass"),
        (doctest, " - compile", 101, "FAILED", "FAILED. 0 passed; 1 failed", "fail"),
        (doctest, " - should panic", 0, "ok", "ok. 1 passed; 0 failed", "pass"),
        (doctest, " - should panic", 101, "FAILED", "FAILED. 0 passed; 1 failed", "fail"),
    ] {
        let output = format!("\nrunning 1 test\ntest {name}{mode} ... {status}\n\ntest result: {summary}; 0 ignored\n");
        assert_eq!(cargo_outcome(Some(code), &output, name).0, expected, "{name}{mode} {status}");
    }
    let name = "run::versions_from_tests::versions_come_from_the_cargo_and_rustc_lines_of_a_cargo_check";
    let captured = r#"running 1 test
test run::versions_from_tests::versions_come_from_the_cargo_and_rustc_lines_of_a_cargo_check ... FAILED

failures:

---- run::versions_from_tests::versions_come_from_the_cargo_and_rustc_lines_of_a_cargo_check stdout ----

thread 'run::versions_from_tests::versions_come_from_the_cargo_and_rustc_lines_of_a_cargo_check' (387496358) panicked at crates/runners/src/run/versions_from_tests.rs:117:5:
row: declared tool on a command check: versions {}, expected {"docker": "24.0.6"}


failures:
    run::versions_from_tests::versions_come_from_the_cargo_and_rustc_lines_of_a_cargo_check

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 361 filtered out; finished in 0.00s

error: test failed, to rerun pass `--lib`
"#;
    let text = "\nthread 'run::versions_from_tests::versions_come_from_the_cargo_and_rustc_lines_of_a_cargo_check' \
                (387496358) panicked at crates/runners/src/run/versions_from_tests.rs:117:5:\n\
                row: declared tool on a command check: versions {}, expected {\"docker\": \"24.0.6\"}\n\n\n";
    assert_eq!(cargo_outcome(Some(101), captured, name).0, "fail");
    assert_eq!(cargo_file(Some(101), captured, &[name]), Some(vec![("fail".into(), text.into())]));

    let same = "take_git_slot_integration::a_stopped_call_frees_its_slot";
    let cap = "git_vcs_process_cap::the_cap_holds_at_n_across_processes";
    let child = "git_vcs_process_cap::cap_child";
    let success = "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 612 filtered out";
    let failure = "test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 612 filtered out";
    for (parent, nested, text, status, code, summary, expected) in [
        (same, same, "", "ok", 0, success, "pass"),
        (cap, child, "slot acquired\n", "ok", 0, success, "pass"),
        (cap, child, "slot acquired\n", "FAILED", 101, failure, "fail"),
    ] {
        let start = format!("\nrunning 1 test\ntest {parent} ... \nrunning 1 test\ntest {nested} ... ");
        for code in [None, Some(0), Some(101)] {
            assert_eq!(cargo_outcome(code, &start, parent).0, "error", "{parent} {code:?}");
        }
        let output = format!(
            "{start}{text}ok\n\n{success}; finished in 0.31s\n\n{status}\n\n{summary}; finished in 0.35s\n\n"
        );
        assert_eq!(cargo_outcome(Some(code), &output, parent).0, expected, "{parent} {status}");
    }
}
#[test]
fn cargo_quoted_children_leave_only_parent_failures() {
    let child = "running 1 test\ntest one ... FAILED\n\nfailures:\n\n---- one stdout ----\nboom\n\n\
                 failures:\n    one\n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored\n";
    for (case, captured, text) in [
        ("same name", child, "\n\nboom\n\n\n\n"),
        ("unfinished", "failures:\nrunning 1 test\nchild killed\n", "child killed\n\n"),
    ] {
        let output = format!(
            "running 1 test\ntest one ... FAILED\n\nfailures:\n\n---- one stdout ----\n{captured}\n\
             failures:\n    one\n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored\n"
        );
        assert_eq!(cargo_outcome(Some(101), &output, "one").0, "fail", "{case}");
        assert_eq!(cargo_file(Some(101), &output, &["one"]), Some(vec![("fail".into(), text.into())]), "{case}");
    }

    for (captured, trailer, text) in [
        (child, "", "\n\nboom\n\n\n\n"),
        ("running 1 test\nchild killed\n", "error: test failed, to rerun pass `--lib`\n", "child killed\n\n"),
    ] {
        let output = format!(
            "running 2 tests\ntest a ... FAILED\ntest b ... FAILED\n\nfailures:\n\n---- a stdout ----\n{captured}\n\
             ---- b stdout ----\nb failed\n\nfailures:\n    a\n    b\n\ntest result: FAILED. 0 passed; 2 failed; 0 ignored\n{trailer}"
        );
        assert_eq!(cargo_outcome(Some(101), &output, "a").0, "error", "{captured}");
        assert_eq!(cargo_file(Some(101), &output, &["a", "b"]), Some(vec![
            ("fail".into(), text.into()),
            ("fail".into(), "b failed\n\n".into()),
        ]), "{captured}");
    }

    let output = "running 1 test\ntest a ... FAILED\n\nfailures:\n\n---- a stdout ----\nrunning 1 test\nchild killed\n\n\
                  failures:\n    a\n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored\n\n\
                  error: test failed, to rerun pass `--lib`\n     Running tests/c.rs (target/debug/deps/c-0)\n\n\
                  running 1 test\ntest c ... FAILED\n\nfailures:\n\n---- c stdout ----\ncboom\n\n\
                  failures:\n    c\n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored\n";
    assert_eq!(cargo_failures(Some(101), output, &["a", "c"]), [
        Some(("fail".into(), "child killed\n\n".into())),
        Some(("fail".into(), "cboom\n\n".into())),
    ]);

    let output = "running 1 test\ntest pp ... FAILED\n\nfailures:\n\n---- pp stdout ----\nrunning 2 tests\ntest a ... ok\nchild killed\n\n\
                  failures:\n    pp\n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored\n\n\
                  error: test failed, to rerun pass `--lib`\n     Running tests/s.rs (target/debug/deps/s-0)\n\n\
                  running 1 test\ntest s ... FAILED\n\nfailures:\n\n---- s stdout ----\nsboom\n\n\
                  failures:\n    s\n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored\n";
    assert_eq!(cargo_failures(Some(101), output, &["pp", "s"]), [
        Some(("fail".into(), "child killed\n\n".into())),
        Some(("fail".into(), "sboom\n\n".into())),
    ]);

    let output = "running 1 test\ntest a ... FAILED\n\nfailures:\n\n---- a stdout ----\nrunning 1 test\ntest x ... FAILED\n\n\
                  failures:\n\n---- x stdout ----\nxboom\n\nfailures:\n    x\n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored\n\
                  running 1 test\ntest y ... ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored\n\n\
                  failures:\n    a\n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored\n";
    assert_eq!(cargo_outcome(Some(101), output, "a").0, "fail");
    assert_eq!(cargo_file(Some(101), output, &["a"]), Some(vec![("fail".into(), "\n\nxboom\n\n\n\n\n".into())]));
}

#[test]
fn cargo_own_transcripts_from_ccvcslib() {
    let fixture = include_str!("fixtures/ccvcslib-2.0.13-runs.txt");
    let mut blocks = Vec::new();
    for line in fixture.lines() {
        if line.starts_with("ran ") {
            let name = line.split_once("did not run exactly ").unwrap().1.strip_suffix(')').unwrap();
            blocks.push((name, String::new()));
        } else {
            let body = &mut blocks.last_mut().unwrap().1;
            body.push_str(line.strip_prefix("    ").unwrap());
            body.push('\n');
        }
    }
    assert_eq!(blocks.len(), 14);
    for (name, body) in blocks {
        assert_eq!(cargo_outcome(Some(0), &body, name), ("pass".into(), "".into()), "{name}");
    }
}
