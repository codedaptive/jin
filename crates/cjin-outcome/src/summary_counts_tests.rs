// codechi:test zut
use super::summary_counts;

#[test]
fn section_counts_agree() {
    let two = "ok. 2 passed; 0 failed; 0 ignored";
    let extra = ["running 2 tests", "test a ... ok", "test x ... ignored", "test b ... ok"];
    for (case, summary, lines, passed, expected) in [
        ("all agree", two, &["running 2 tests", "test a ... ok", "test b ... ok"][..], 2, true),
        ("running two with three lines", "ok. 2 passed; 0 failed; 1 ignored", &extra, 2, false),
        ("extra ignored line", two, &extra[1..], 2, false),
        ("no running line", two, &["test a ... ok", "test b ... ok"], 2, true),
        ("ignored counted", "ok. 1 passed; 0 failed; 1 ignored", &["test a ... ok", "test b ... ignored"], 1, true),
    ] {
        assert_eq!(summary_counts(Some(0), summary, lines, passed, 0), expected, "{case}");
    }
}
