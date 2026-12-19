// codechi:test zut
use cjin_outcome::cargo_file;

#[test]
fn cargo_file_answers_only_for_the_asked_tests_and_reads_asked_skips() {
    let output = "test a ... ok\ntest b ... ok\ntest result: ok. 2 passed; 0 failed; 0 ignored;";
    assert!(cargo_file(Some(0), output, &["a", "b"]).is_some());
    assert!(cargo_file(None, output, &["a", "b"]).is_none());
    assert!(cargo_file(Some(0), &output.replace("test b", "test a"), &["a", "b"]).is_none());
    assert!(cargo_file(Some(0), &output.replace("2 passed", "1 passed"), &["a", "b"]).is_none());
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
            Some(entries) => {
                let outcomes: Vec<_> = entries.iter().map(|(outcome, _)| outcome.as_str()).collect();
                if outcomes != want || skipped_name.is_some_and(|name| !entries.get(1).is_some_and(|(_, text)| text.contains(name))) {
                    failures.push(format!("{case}: got {entries:?}, expected outcomes {want:?} and skipped text containing {skipped_name:?}"));
                }
            }
            None => failures.push(format!("{case}: got None, expected outcomes {want:?}")),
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
