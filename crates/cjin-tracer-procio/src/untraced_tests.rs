// codechi:test zut
use super::untraced::untraced;
use procio::{Outcome, RunReport};
use std::ffi::OsStr;
use std::time::Duration;

#[test]
fn untraced_keeps_exit_output_and_wall() {
    let mut failed = Vec::new();
    for (code, output) in [(0, "1 passed"), (1, "1 failed")] {
        let result = std::panic::catch_unwind(|| {
            let report = RunReport {
                outcome: Outcome::Exited { code },
                wall: Duration::from_millis(37),
                cpu: None,
                seen: None,
                start_failed: None,
                ended_by_jin: false,
                tracer_fault: None,
                no_temp_folder: None,
            };
            let run = untraced(
                OsStr::new("python"), "scratch unavailable", &report, output.into(),
                Duration::from_secs(30), None,
            );
            assert_eq!(run.code, Some(code));
            assert_eq!(run.output, output);
            assert_eq!(run.wall, Duration::from_millis(37));
            assert_eq!(run.unseen, ["python (TracerCannotStart: scratch unavailable)"]);
            assert!(run.reads.is_empty());
            assert!(run.created.is_empty());
        });
        if result.is_err() { failed.push(code); }
    }
    assert!(failed.is_empty(), "failed exit codes: {failed:?}");
}
