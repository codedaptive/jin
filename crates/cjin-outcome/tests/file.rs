// codechi:test zut
use cjin_outcome::cargo_file;

#[test]
fn incomplete_duplicate_and_crashed_harnesses_cannot_answer() {
    let output = "test a ... ok\ntest b ... ok\ntest result: ok. 2 passed; 0 failed; 0 ignored;";
    assert!(cargo_file(Some(0), output, &["a", "b"]).is_some());
    assert!(cargo_file(None, output, &["a", "b"]).is_none());
    assert!(cargo_file(Some(0), &output.replace("test b", "test a"), &["a", "b"]).is_none());
    assert!(cargo_file(Some(0), &output.replace("2 passed", "1 passed"), &["a", "b"]).is_none());
    assert!(cargo_file(Some(0), output, &["a", "c"]).is_none());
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
