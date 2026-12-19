#[cfg(unix)]
mod version_question {
    use crate::{version_question, Ended};
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;
    use std::time::Duration;

    #[test]
    fn answers_and_tool_faults() {
        let ended = |code: Option<i32>, stdout: &str, stderr: &str, stopped| Ok(Ended {
            status: code.map(|code| ExitStatus::from_raw(code << 8)),
            stdout: stdout.into(), stderr: stderr.into(), limit: Duration::from_secs(30),
            bounded: false, held: false, stopped,
        });
        for (name, result, tool, asked, root, expected) in [
            ("unreadable", ended(Some(0), "first", "second", false), "cargo", "cargo -V", "a",
                Ok("firstsecond")),
            ("toolchain", ended(Some(1), "", "error: toolchain 'nightly-2026-01-01' is not installed\n", false),
                "cargo", "cargo -V", "a",
                Err("4:a: cargo could not answer cargo -V: exited with 1: error: toolchain 'nightly-2026-01-01' is not installed\n\
                     tool fault: tool-failed; slower path: cargo -V run by hand until it answers, then the same command")),
            ("tail", ended(Some(2), "partial", "first\nlast\n  \n", false), "rustc", "rustc -vV", "b",
                Err("4:b: rustc could not answer rustc -vV: exited with 2: last\n\
                     tool fault: tool-failed; slower path: rustc -vV run by hand until it answers, then the same command")),
            ("spawn", Err("cargo: No such file or directory (os error 2)".into()), "cargo", "cargo -V", "",
                Err("4:the top: cargo could not answer cargo -V: cargo: No such file or directory (os error 2)\n\
                     tool fault: tool-failed; slower path: cargo -V run by hand until it answers, then the same command")),
            ("fault", Err("4:already classified".into()), "cargo", "cargo -V", "", Err("4:already classified")),
            ("bound", Err("cargo was stopped at the bound --within gave this invocation".into()),
                "cargo", "cargo -V", "", Err("cargo was stopped at the bound --within gave this invocation")),
            ("stop error", Err("because Jin was told to stop".into()), "swift", "swift --version", "",
                Err("because Jin was told to stop")),
            ("stopped", ended(None, "partial", "", true), "swift", "swift --version", "",
                Err("swift --version was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.")),
            ("deadline", ended(None, "", "", false), "swift", "swift --version", "",
                Err("4:swift --version was stopped at the 30 s deadline, with every process it started.\n\
                     tool fault: build-timeout; slower path: [limits] build = \"1m\" in jin.toml")),
        ] {
            let answer = version_question(result, tool, asked, root);
            assert_eq!(answer.as_deref().map_err(String::as_str), expected, "{name}");
        }
    }
}
