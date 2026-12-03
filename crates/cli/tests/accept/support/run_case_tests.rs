use super::run_case::case_checks;
use super::{report_line, write_file, Checks, World};

fn case_line(item: u32, body: impl FnOnce(&World, &mut Checks)) -> String {
    report_line(item, &case_checks(body).0)
}

#[test]
#[ignore = "acceptance: make accept"]
fn a_passing_body_gives_a_pass_line() {
    let line = case_line(98, |w, c| c.check(w.root.is_dir(), "the world's folder is there"));
    assert_eq!(line, "item 98 PASS the world's folder is there");
}

#[test]
#[ignore = "acceptance: make accept"]
fn a_failing_check_gives_a_fail_line() {
    assert_eq!(case_line(97, |_, c| c.check(false, "exit 1, saw exit 0")), "item 97 FAIL exit 1, saw exit 0");
}

#[test]
#[ignore = "acceptance: make accept"]
fn a_panicking_body_is_a_harness_failure() {
    let line = case_line(96, |_, c| {
        c.check(true, "before the panic");
        panic!("git commit exited 128");
    });
    assert_eq!(line, "item 96 FAIL harness: git commit exited 128");
    let formatted = case_line(95, |_, _| panic!("code {}", 7));
    assert_eq!(formatted, "item 95 FAIL harness: code 7");
}

#[test]
#[ignore = "acceptance: make accept"]
fn a_body_that_checks_nothing_fails() {
    assert_eq!(case_line(94, |_, _| {}), "item 94 FAIL no checks");
}

#[test]
#[ignore = "acceptance: make accept"]
fn a_failing_case_carries_its_ccjin_logs() {
    let write_log = |w: &World| write_file(&w.root, "r/.jin/logs/x.log", "cargo said why\n");
    let (_, failed) = case_checks(|w, c| {
        write_log(w);
        c.check(false, "exit 0, saw exit 101");
    });
    assert!(failed.contains("== r/.jin/logs/x.log"), "{failed:?}");
    assert!(failed.contains("cargo said why"), "{failed:?}");
    let (_, passed) = case_checks(|w, c| {
        write_log(w);
        c.check(true, "exit 0");
    });
    assert_eq!(passed, "");
}
