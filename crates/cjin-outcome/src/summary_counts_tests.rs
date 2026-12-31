// codechi:test zut
use super::summary_counts;

#[test]
fn section_counts_agree() {
    let two = "ok. 2 passed; 0 failed; 0 ignored";
    let extra = ["running 2 tests", "test a ... ok", "test x ... ignored", "test b ... ok"];
    for (case, code, summary, lines, passed, failed, expected) in [
        ("all agree", Some(0), two, &["running 2 tests", "test a ... ok", "test b ... ok"][..], 2, 0, true),
        ("running two with three lines", Some(0), "ok. 2 passed; 0 failed; 1 ignored", &extra, 2, 0, false),
        ("extra ignored line", Some(0), two, &extra[1..], 2, 0, false),
        ("no running line", Some(0), two, &["test a ... ok", "test b ... ok"], 2, 0, true),
        ("ignored counted", Some(0), "ok. 1 passed; 0 failed; 1 ignored", &["test a ... ok", "test b ... ignored"], 1, 0, true),
        ("one pass", Some(0), "ok. 1 passed; 0 failed; 0 ignored", &["test a ... ok"], 1, 0, true),
        ("one fail", Some(101), "FAILED. 0 passed; 1 failed; 0 ignored", &["test a ... FAILED"], 0, 1, true),
        ("pass with exit 101", Some(101), "ok. 1 passed; 0 failed", &["test a ... ok"], 1, 0, false),
        ("fail with exit 0", Some(0), "FAILED. 0 passed; 1 failed", &["test a ... FAILED"], 0, 1, false),
        ("no exit", None, "ok. 1 passed; 0 failed", &["test a ... ok"], 1, 0, false),
        ("count differs", Some(0), "ok. 2 passed; 0 failed", &["test a ... ok"], 1, 0, false),
        ("word differs", Some(0), "FAILED. 1 passed; 0 failed", &["test a ... ok"], 1, 0, false),
    ] {
        assert_eq!(summary_counts(code, summary, lines, passed, failed), expected, "{case}");
    }
}
