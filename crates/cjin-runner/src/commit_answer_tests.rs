#[cfg(unix)]
#[test]
fn commit_requires_success_without_a_stop() {
    use std::{os::unix::process::ExitStatusExt, process::ExitStatus, time::Duration};

    for (raw, stopped, process_stopped, expected) in [
        (0, false, false, Some("abc123")),
        (0, true, false, None),
        (256, false, false, None),
        (0, false, true, None),
    ] {
        let ended = crate::Ended {
            status: Some(ExitStatus::from_raw(raw)),
            stdout: "abc123\n".into(), stderr: String::new(), limit: Duration::ZERO,
            bounded: false, held: false, stopped: process_stopped,
        };
        assert_eq!(super::commit_answer(ended, stopped).as_deref(), expected,
            "raw={raw}, stopped={stopped}, Ended.stopped={process_stopped}");
    }
}
