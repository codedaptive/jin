// codechi:test zut
use cjin_outcome::cargo_file;

type Row = (&'static str, &'static str, &'static [&'static str], Option<&'static [&'static str]>, Option<&'static str>);

#[test]
fn cargo_file_answers_only_for_the_asked_tests_and_reads_asked_skips() {
    let output = "test a ... ok\ntest b ... ok\ntest result: ok. 2 passed; 0 failed; 0 ignored;";
    assert!(cargo_file(Some(0), output, &["a", "b"]).is_some());
    assert!(cargo_file(None, output, &["a", "b"]).is_none());
    assert!(cargo_file(Some(0), &output.replace("test b", "test a"), &["a", "b"]).is_none());
    assert!(cargo_file(Some(0), &output.replace("2 passed", "1 passed"), &["a", "b"]).is_none());
    assert!(cargo_file(Some(0), output, &["a", "c"]).is_none());
    let cancelling = "running 2 tests\ntest a ... xFAILED\nok\ntest b ... yok\nFAILED\n\ntest result: FAILED. 1 passed; 1 failed; 0 ignored";
    assert_eq!(cargo_file(Some(101), cancelling, &["a", "b"]), None, "two glued tests whose joins cancel");
    let trailing = "running 2 tests\ntest a ... \nFAILED\nxok\ntest b ... \nok\nyFAILED\n\ntest result: FAILED. 1 passed; 1 failed; 0 ignored";
    assert_eq!(cargo_file(Some(101), trailing, &["a", "b"]), None, "child text after a bare status is not a clean join");
    let leftover = "running 3 tests\ntest d ... \nok\ntest a ... \nFAILED\ntest z ... ok\nok\nFAILED\n\ntest result: FAILED. 2 passed; 1 failed; 0 ignored\n";
    assert_eq!(cargo_file(Some(101), leftover, &["d", "a", "z"]), None, "a status left over after the joins");
    let quoted = "running 2 tests\ntest a ... helper\nok\ntest b ... FAILED\n\nfailures:\n\n---- b stdout ----\nok\n\nfailures:\n    b\n\ntest result: FAILED. 1 passed; 1 failed; 0 ignored\n";
    assert_eq!(cargo_file(Some(101), quoted, &["a", "b"]), Some(vec![
        ("pass".into(), "test a ... pass".into()),
        ("fail".into(), "ok\n\n".into()),
    ]), "a status in another test's failure text");
    let hidden = "running 2 tests\ntest a ... \nok\nfailures:\nFAILED\ntest b ... \nFAILED\nfailures:\nok\ntest result: FAILED. 1 passed; 1 failed\n";
    assert_eq!(cargo_file(Some(101), hidden, &["a", "b"]), None, "statuses hidden after a printed failures line");
    let ends = "running 1 test\ntest a ... helper\nFAILED\ntest result: FAILED. 0 passed; 1 failed\n";
    assert_eq!(cargo_file(None, ends, &["a"]), None, "a helper summary ending a run with no exit");
    assert_eq!(cargo_file(Some(101), ends, &["a"]).map(|entries| entries[0].0.clone()), Some("fail".into()), "the same run exiting 101");

    let rows: [Row; 4] = [
        ("picked ignored", "test a ... ok\ntest b ... ignored\ntest result: ok. 1 passed; 0 failed; 1 ignored;", &["a", "b"], Some(&["pass", "skipped"]), Some("b")),
        ("unpicked ignored", "test a ... ok\ntest c ... ignored\ntest result: ok. 1 passed; 0 failed; 1 ignored;", &["a"], Some(&["pass"]), None),
        ("picked ignored with reason", "test a ... ok\ntest b ... ignored, slow\ntest result: ok. 1 passed; 0 failed; 1 ignored;", &["a", "b"], Some(&["pass", "skipped"]), Some("b")),
        ("glued status and matching summary", "test a ... /tmp/x: replacing existing signature\nok\ntest b ... ok\n\ntest result: ok. 2 passed; 0 failed; 0 ignored;", &["a", "b"], Some(&["pass", "pass"]), None),
    ];
    let mut failures = Vec::new();
    for (case, output) in [
        ("forged FAILED", "running 2 tests\ntest a ... helper\nFAILED\nok\ntest b ... ok\n\ntest result: ok. 2 passed; 0 failed; 0 ignored\n"),
        ("forged duplicate FAILED line", "running 2 tests\ntest a ... ok\ntest a ... FAILED\ntest b ... ok\n\ntest result: ok. 2 passed; 0 failed; 0 ignored\n"),
        ("forged extra test line", "running 2 tests\ntest a ... ok\ntest x ... ignored\ntest b ... ok\n\ntest result: ok. 2 passed; 0 failed; 0 ignored\n"),
    ] {
        let file = cargo_file(Some(0), output, &["a", "b"]);
        let kept = cjin_outcome::cargo_failures(Some(0), output, &["a", "b"]);
        if file.is_some() || kept != [None, None] {
            failures.push(format!("{case}: got {file:?}, kept {kept:?}, expected None and [None, None]"));
        }
    }
    for (case, output, names, want, skipped_name) in rows {
        let result = cargo_file(Some(0), output, names);
        match (result, want) {
            (Some(entries), Some(want)) => {
                let outcomes: Vec<_> = entries.iter().map(|(outcome, _)| outcome.as_str()).collect();
                if outcomes != want || skipped_name.is_some_and(|name| !entries.get(1).is_some_and(|(_, text)| text.contains(name))) {
                    failures.push(format!("{case}: got {entries:?}, expected outcomes {want:?} and skipped text containing {skipped_name:?}"));
                }
            }
            (None, None) => (),
            (result, want) => failures.push(format!("{case}: got {result:?}, expected outcomes {want:?}")),
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// Ruling 91: a run of one test at a time that was stopped keeps what finished, and names the test it was running.
#[test]
fn a_stopped_run_keeps_the_tests_that_ended_and_names_the_one_running() {
    let output = "running 4 tests\ntest a ... ok\ntest b ... FAILED\ntest c ... ";
    let (ended, running) = cjin_outcome::cargo_finished(output, &["a", "b", "c", "d"]);
    let outcomes: Vec<_> = ended.iter().map(|e| e.as_ref().map(|(o, _)| o.as_str())).collect();
    assert_eq!(outcomes, [Some("pass"), Some("fail"), None, None]);
    assert_eq!(running, Some(2));
    let (ended, running) = cjin_outcome::cargo_finished("test a ... ok\ntest a ... ok\n", &["a"]);
    assert_eq!((ended[0].is_none(), running), (true, None), "a test reported twice is not certain");
    let rows: [(&str, &str, &[&str]); 3] = [
        ("bare status, stopped", "running 1 test\ntest a ... \nok\n", &["a"]),
        ("helper-printed summary in a stopped run", "running 2 tests\ntest a ... helper says\nok\ntest result: ok. 1 passed; 0 failed\n", &["a", "b"]),
        ("stopped, helper summary, failure", "running 1 test\ntest a ... helper\nFAILED\ntest result: FAILED. 0 passed; 1 failed\n", &["a"]),
    ];
    let mut failures = Vec::new();
    for (case, output, names) in rows {
        let (ended, _) = cjin_outcome::cargo_finished(output, names);
        if ended[0].is_some() {
            failures.push(format!("{case}: got {:?}, expected None", ended[0]));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

const PANICS: &str = "\nrunning 2 tests\ntest a - should panic ... ok\ntest b - should panic ... FAILED\n\nfailures:\n\n\
                      ---- b stdout ----\nnote: test did not panic as expected\n\nfailures:\n    b\n\n\
                      test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n";

#[test]
fn a_file_run_reads_its_own_transcript() {
    assert_eq!(cargo_file(Some(101), PANICS, &["a", "b"]).unwrap(), [
        ("pass".into(), "test a ... pass".into()),
        ("fail".into(), "note: test did not panic as expected\n\n".into()),
    ]);
    let wait = "git_vcs_under::deadline_stops_wait_for_a_slot";
    let commit = "git_vcs_under::deadline_stops_commit_child_and_frees_slots";
    let child = "running 1 test\ntest git_vcs_process_cap::cap_child ... ok\n\n\
                 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 401 filtered out; finished in 0.31s\n\n";
    for gap in ["\n", ""] {
        let group = format!(
            "\nrunning 2 tests\ntest {wait} ... {gap}{child}ok\ntest {commit} ... \n{child}ok\n\n\
             test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 400 filtered out; finished in 1.20s\n\n"
        );
        assert_eq!(cargo_file(Some(0), &group, &[commit, wait]).unwrap(), [
            ("pass".into(), format!("test {commit} ... pass")),
            ("pass".into(), format!("test {wait} ... pass")),
        ], "gap {gap:?}");
    }
    let (ended, running) = cjin_outcome::cargo_finished(PANICS, &["a", "b"]);
    let outcomes: Vec<_> = ended.iter().map(|e| e.as_ref().map(|(o, _)| o.as_str())).collect();
    assert_eq!((outcomes, running), (vec![Some("pass"), Some("fail")], None));
    let started = format!("\nrunning 2 tests\ntest a ... ok\ntest {wait} ... \nrunning 1 test\ntest git_vcs_process_cap::cap_child ... ");
    for output in [
        format!("{started}ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 401 filtered out; finished in 0.31s\n\n"),
        started.clone(),
    ] {
        let (ended, running) = cjin_outcome::cargo_finished(&output, &["a", wait]);
        let outcomes: Vec<_> = ended.iter().map(|e| e.as_ref().map(|(o, _)| o.as_str())).collect();
        assert_eq!((outcomes, running), (vec![Some("pass"), None], Some(1)), "{output:?}");
    }
}

#[test]
fn a_child_runs_failure_is_not_its_parents() {
    let name = "take_git_slot_integration::a_stopped_call_frees_its_slot";
    let summary = "test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 612 filtered out";
    let child = format!(
        "\nrunning 1 test\ntest {name} ... \nrunning 1 test\ntest {name} ... FAILED\n\nfailures:\n\n---- {name} stdout ----\n\
         child panicked\n\nfailures:\n    {name}\n\n{summary}; finished in 0.31s\n\n"
    );
    let parent = format!(
        "{child}FAILED\n\nfailures:\n\n---- {name} stdout ----\nstopped test child failed\n\nfailures:\n    {name}\n\n\
         {summary}; finished in 0.35s\n\n"
    );
    let rows = [
        ("contradictory summary", Some(0), "test a ... helper\nFAILED\n\ntest result: ok. 1 passed; 0 failed\n", None),
        ("two bare statuses", Some(0), "test a ... helper\nFAILED\nok\n\ntest result: ok. 1 passed; 0 failed\n", None),
        ("stopped without summary", None, "running 1 test\ntest a ... helper\nFAILED\n", None),
        ("bare FAILED under a passing summary", Some(0), "test a ... \nFAILED\n\ntest result: ok. 1 passed; 0 failed\n", None),
        ("helper summary before the real one", Some(0), "running 1 test\ntest a ... helper\nFAILED\ntest result: FAILED. 0 passed; 1 failed\nok\n\ntest result: ok. 1 passed; 0 failed\n", None),
        ("helper summary ends a run with no exit", None, "running 1 test\ntest a ... helper\nFAILED\ntest result: FAILED. 0 passed; 1 failed\n", None),
        ("helper summary ends a run that exited 101", Some(101), "running 1 test\ntest a ... helper\nFAILED\ntest result: FAILED. 0 passed; 1 failed\n", Some("test a ... FAILED")),
        ("glued FAILED with its summary and exit", Some(101), "running 1 test\ntest a ... helper\nFAILED\n\ntest result: FAILED. 0 passed; 1 failed\n", Some("test a ... FAILED")),
        ("a clean FAILED with exit 134", Some(134), "running 2 tests\ntest a ... FAILED\ntest b ... ok\n\ntest result: FAILED. 1 passed; 1 failed; 0 ignored\n", None),
        ("a clean FAILED with a signal", None, "running 2 tests\ntest a ... FAILED\ntest b ... ok\n", None),
        ("a clean FAILED with exit 101 and 0 failed", Some(101), "running 2 tests\ntest a ... FAILED\ntest b ... ok\n\ntest result: FAILED. 1 passed; 0 failed; 0 ignored\n", None),
        ("a clean FAILED with exit 101 and its summary", Some(101), "running 2 tests\ntest a ... FAILED\ntest b ... \n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored\n", Some("test a ... FAILED")),
    ];
    let mut failures = Vec::new();
    for (case, code, output, want) in rows {
        let actual = cjin_outcome::cargo_failures(code, output, &["a"]);
        if actual != [want.map(|text| ("fail".to_string(), text.to_string()))] {
            failures.push(format!("{case}: got {actual:?}, expected {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
    assert_eq!(cjin_outcome::cargo_failures(Some(101), &child, &[name]), [None]);
    assert_eq!(
        cjin_outcome::cargo_failures(Some(101), PANICS, &["a", "b"]),
        [None, Some(("fail".to_string(), "note: test did not panic as expected\n\n".to_string()))]
    );
    assert_eq!(
        cjin_outcome::cargo_failures(Some(101), &parent, &[name]),
        [Some(("fail".to_string(), "stopped test child failed\n\n".to_string()))]
    );
}
