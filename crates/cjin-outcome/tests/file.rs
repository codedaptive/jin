// codechi:test zut
use cjin_outcome::cargo_file;

#[test]
fn cargo_file_answers_only_for_the_asked_tests_and_reads_asked_skips() {
    let output = "test a ... ok\ntest b ... ok\ntest result: ok. 2 passed; 0 failed; 0 ignored;";
    assert!(matches!(cargo_file(Some(0), output, &["a", "b"]), Some(Ok(_))));
    assert!(cargo_file(None, output, &["a", "b"]).is_none());
    assert!(cargo_file(Some(0), &output.replace("test b", "test a"), &["a", "b"]).is_none());
    let why = cargo_file(Some(0), &output.replace("2 passed", "1 passed"), &["a", "b"]).unwrap().unwrap_err();
    assert!(why.contains("1 passed") && why.contains("2 passed"), "{why}");
    assert!(cargo_file(Some(0), output, &["a", "c"]).is_none());

    let rows: [(&str, &str, &[&str], &[&str], Option<&str>); 3] = [
        ("picked ignored", "test a ... ok\ntest b ... ignored\ntest result: ok. 1 passed; 0 failed; 1 ignored;", &["a", "b"], &["pass", "skipped"], Some("b")),
        ("unpicked ignored", "test a ... ok\ntest c ... ignored\ntest result: ok. 1 passed; 0 failed; 1 ignored;", &["a"], &["pass"], None),
        ("picked ignored with reason", "test a ... ok\ntest b ... ignored, slow\ntest result: ok. 1 passed; 0 failed; 1 ignored;", &["a", "b"], &["pass", "skipped"], Some("b")),
    ];
    let mut failures = Vec::new();
    for (case, output, names, want, skipped_name) in rows {
        let result = cargo_file(Some(0), output, names);
        match result {
            Some(Ok(entries)) => {
                let outcomes: Vec<_> = entries.iter().map(|(outcome, _)| outcome.as_str()).collect();
                if outcomes != want || skipped_name.is_some_and(|name| !entries.get(1).is_some_and(|(_, text)| text.contains(name))) {
                    failures.push(format!("{case}: got {entries:?}, expected outcomes {want:?} and skipped text containing {skipped_name:?}"));
                }
            }
            other => failures.push(format!("{case}: got {other:?}, expected outcomes {want:?}")),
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
}

const PANICS: &str = "\nrunning 2 tests\ntest a - should panic ... ok\ntest b - should panic ... FAILED\n\nfailures:\n\n\
                      ---- b stdout ----\nnote: test did not panic as expected\n\nfailures:\n    b\n\n\
                      test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n";

#[test]
fn a_file_run_reads_its_own_transcript() {
    assert_eq!(cargo_file(Some(101), PANICS, &["a", "b"]).unwrap().unwrap(), [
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
        assert_eq!(cargo_file(Some(0), &group, &[commit, wait]).unwrap().unwrap(), [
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
    assert_eq!(cjin_outcome::cargo_failures(&child, &[name]), [None]);
    assert_eq!(
        cjin_outcome::cargo_failures(PANICS, &["a", "b"]),
        [None, Some(("fail".to_string(), "note: test did not panic as expected\n\n".to_string()))]
    );
    assert_eq!(
        cjin_outcome::cargo_failures(&parent, &[name]),
        [Some(("fail".to_string(), "stopped test child failed\n\n".to_string()))]
    );
}
