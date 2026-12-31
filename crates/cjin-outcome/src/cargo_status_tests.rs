// codechi:test zut
use super::cargo_status;

#[test]
fn the_status_is_libtests_word_that_ends_the_entry() {
    let end = ["", "test result: ok."];
    for (row, first, after, want) in [
        ("ok", "ok", &[][..], Some(("pass", false))),
        ("ok then stray", "ok", &["stray", "", "test result: ok."], Some(("pass", true))),
        ("FAILED", "FAILED", &[], Some(("fail", false))),
        ("ignored", "ignored", &end, Some(("skipped", false))),
        ("ignored with reason", "ignored, slow", &[], Some(("skipped", false))),
        ("own line then ok", "skipped: x", &["ok", "", "test result: ok."], Some(("pass", true))),
        ("own text glued to ok", "skipped: xok", &end, Some(("pass", true))),
        ("own text glued to FAILED", "skipped: xFAILED", &["", "failures:"], Some(("fail", true))),
        ("own ok line then FAILED", "x", &["ok", "FAILED", "", "failures:", "ok"], Some(("fail", true))),
        ("own ok word then FAILED", "ok", &["FAILED", "", "failures:"], Some(("fail", true))),
        ("own FAILED word then ok", "FAILED", &["ok", "", "test result: ok."], Some(("pass", true))),
        ("own ignored word then ok", "ignored", &["ok", "", "test result: ok."], Some(("pass", true))),
        ("own running line is not a marker", "x ok", &["running check", "ok", "", "test result: ok."], Some(("pass", true))),
        ("own test line without dots is not a marker", "x", &["test fixture ready", "ok", "", "test result: ok."], Some(("pass", true))),
        ("own ignored word, no status", "ignored", &["x", "", "test result: ok."], None),
        ("own text that says ignored", "skipped: x", &["ignored", "", "test result: ok."], None),
        ("own line ending ok, output cut", "skipped: x", &["all ok"], None),
        ("own text glued to ok, output cut", "skipped: xok", &[], None),
        ("no status before the next test", "skipped: x", &["test b ... ok"], None),
        ("no status before the summary", "skipped: x", &end, None),
        ("no status before a quoted failure", "x", &["---- t stdout ----", "ok"], None),
        ("nothing", "", &[], None),
    ] {
        assert_eq!(cargo_status(first, after.iter().copied()), want, "{row}");
    }
}
