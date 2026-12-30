use super::PendingResult;
use crate::SavedRun;
use cjin_rows::{Reason, Row, WT};

#[test]
fn keeps_every_field_of_a_saved_run() {
    let rows = [Row::new(WT, "src/a.rs", "h1")];
    let members = [Row::new(WT, "src/b.rs", "h2")];
    for (name, duration_ms, reason, group) in [
        ("every optional field", Some(813), Some(Reason::Exit(3)), Some(("g", "gh", &members[..]))),
        ("no optional field", None, None, None),
    ] {
        let kept = PendingResult::of(&SavedRun {
            test: "a", key: "k", rows: &rows, duration_ms, platform: "macos", outcome: "fail",
            reason: reason.clone(), output: "out", caller: "me", group,
        });
        let run = kept.run();
        assert_eq!((run.test, run.key, run.platform, run.outcome), ("a", "k", "macos", "fail"), "{name}");
        assert_eq!((run.output, run.caller, run.duration_ms), ("out", "me", duration_ms), "{name}");
        assert_eq!((run.rows, run.reason, run.group), (&rows[..], reason, group), "{name}");
    }
}
