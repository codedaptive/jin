// codechi:test zut
use super::kept_reads;
use cjin_rows::{Row, DECL, WT};

#[test]
fn kept_reads_require_a_complete_tracked_listing_trace() {
    let rows = Some(vec![Row::new(WT, "test_main.py", "a"), Row::new(DECL, "platform", "b")]);
    for (case, parsed, exited, unseen, untracked, expected) in [
        ("no exit code", rows.clone(), false, false, false, None),
        ("unseen program", rows.clone(), true, true, false, None),
        ("untracked file", rows.clone(), true, false, true, None),
        ("invalid session", None, true, false, false, None),
        ("complete", rows, true, false, false,
            Some(vec![Row::new(WT, "test_main.py", "a"), Row::new(DECL, "platform", "b")])),
    ] {
        assert_eq!(kept_reads(parsed, exited, unseen, untracked), expected, "{case}");
    }
}
