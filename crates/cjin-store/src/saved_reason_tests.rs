// codechi:test zut
use super::saved_reason;
use crate::SavedRun;
use cjin_rows::Reason;

#[test]
fn skips_keep_no_reason() {
    for (outcome, output, reason, expected) in [
        ("fail", "", Some(Reason::Exit(3)), Some(&Reason::Exit(3))),
        ("skipped", "", Some(Reason::Exit(3)), None),
        ("error", "the test was skipped when run", Some(Reason::Exit(3)), None),
        ("pass", "", None, None),
    ] {
        let run = SavedRun {
            test: "a", key: "k", rows: &[], duration_ms: 0, platform: "", caller: "", group: None,
            outcome, output, reason,
        };
        assert_eq!(saved_reason(&run), expected, "{outcome}: {output}");
    }
}
