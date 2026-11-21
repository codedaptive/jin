use super::{report_line, Checks};

#[test]
fn a_pass_lists_what_was_shown() {
    let mut c = Checks::new();
    c.check(true, "exit 1");
    c.check(true, "one receipt");
    assert_eq!(report_line(1, &c), "item 01 PASS exit 1; one receipt");
}

#[test]
fn a_fail_gives_the_why() {
    let mut c = Checks::new();
    c.check(true, "held");
    c.check(false, "a");
    c.check(false, "b");
    assert_eq!(report_line(7, &c), "item 07 FAIL a; b");
}

#[test]
fn no_checks_is_a_fail() {
    assert_eq!(report_line(22, &Checks::new()), "item 22 FAIL no checks");
}

#[test]
fn line_breaks_become_spaces() {
    let mut c = Checks::new();
    c.check(false, "saw x\ny\r\nz");
    assert_eq!(report_line(3, &c), "item 03 FAIL saw x y  z");
}

#[test]
fn the_text_is_cut_at_400_chars() {
    let mut c = Checks::new();
    c.check(false, &"é".repeat(500));
    assert_eq!(report_line(2, &c), format!("item 02 FAIL {}", "é".repeat(400)));
}
