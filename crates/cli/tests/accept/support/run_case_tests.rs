use super::run_case::case_checks;
use super::{report_line, Checks, World};

fn case_line(item: u32, body: impl FnOnce(&World, &mut Checks)) -> String {
    report_line(item, &case_checks(body))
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
