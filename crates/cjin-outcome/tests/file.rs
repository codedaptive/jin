// codechi:test zut
use cjin_outcome::cargo_file;

const PANICS: &str = "\nrunning 2 tests\ntest a - should panic ... ok\ntest b - should panic ... FAILED\n\nfailures:\n\n\
                      ---- b stdout ----\nnote: test did not panic as expected\n\nfailures:\n    b\n\n\
                      test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n";

#[test]
fn incomplete_duplicate_and_crashed_harnesses_cannot_answer() {
    let output = "test a ... ok\ntest b ... ok\ntest result: ok. 2 passed; 0 failed; 0 ignored;";
    assert!(cargo_file(Some(0), output, &["a", "b"]).is_some());
    assert!(cargo_file(None, output, &["a", "b"]).is_none());
    assert!(cargo_file(Some(0), &output.replace("test b", "test a"), &["a", "b"]).is_none());
    assert!(cargo_file(Some(0), &output.replace("2 passed", "1 passed"), &["a", "b"]).is_none());
    assert!(cargo_file(Some(0), output, &["a", "c"]).is_none());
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
        let results = cargo_file(Some(0), &group, &[commit, wait]).unwrap();
        assert_eq!(results, [
            ("pass".into(), "test git_vcs_under::deadline_stops_commit_child_and_frees_slots ... pass".into()),
            ("pass".into(), "test git_vcs_under::deadline_stops_wait_for_a_slot ... pass".into()),
        ], "gap {gap:?}");
    }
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
    let (ended, running) = cjin_outcome::cargo_finished(PANICS, &["a", "b"]);
    let outcomes: Vec<_> = ended.iter().map(|e| e.as_ref().map(|(o, _)| o.as_str())).collect();
    assert_eq!((outcomes, running), (vec![Some("pass"), Some("fail")], None));
    let parent = "git_vcs_under::deadline_stops_wait_for_a_slot";
    let started = format!("\nrunning 2 tests\ntest a ... ok\ntest {parent} ... \nrunning 1 test\ntest git_vcs_process_cap::cap_child ... ");
    for output in [
        format!("{started}ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 401 filtered out; finished in 0.31s\n\n"),
        started.clone(),
    ] {
        let (ended, running) = cjin_outcome::cargo_finished(&output, &["a", parent]);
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
