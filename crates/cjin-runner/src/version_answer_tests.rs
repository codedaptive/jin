#[cfg(unix)]
mod version_answer {
    use crate::{version_answer, Ended};
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;
    use std::time::Duration;

    #[test]
    fn only_success_returns_both_streams() {
        let ended = |code: Option<i32>, stdout: &str, stderr: &str| Ok(Ended {
            status: code.map(|code| ExitStatus::from_raw(code << 8)),
            stdout: stdout.into(), stderr: stderr.into(), limit: Duration::ZERO,
            bounded: false, held: false, stopped: code.is_none(),
        });
        for (name, result, expected) in [
            ("stdout", ended(Some(0), "cargo 1.83.0 (5ffbef321 2024-10-29)\n", ""),
                Some("cargo 1.83.0 (5ffbef321 2024-10-29)\n")),
            ("stderr", ended(Some(0), "", "Apple Swift version 6.0.3\n"), Some("Apple Swift version 6.0.3\n")),
            ("both", ended(Some(0), "first", "second"), Some("firstsecond")),
            ("failed", ended(Some(1), "partial", "error"), None),
            ("stopped", ended(None, "partial", ""), None),
            ("missing", Err("rustc: No such file".into()), None),
        ] {
            assert_eq!(version_answer(result).as_deref(), expected, "{name}");
        }
    }
}
