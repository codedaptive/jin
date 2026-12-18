// codechi:test zit
mod common;

use common::{shell, unix_text, TempDir};
use procio::{run_clean, CleanRun, Cmd, Outcome, RunSpec};
use std::fs;
use std::time::Duration;

fn spec(cmd: Cmd, dir: &TempDir) -> RunSpec {
    let mut spec = RunSpec::new(cmd, dir.path("output.log"));
    spec.hang_window = Duration::from_secs(2);
    spec.limit = Some(Duration::from_secs(60));
    spec.kill_grace = Duration::from_secs(1);
    spec.tick = Duration::from_millis(100);
    spec.alive_every = None;
    spec
}

#[test]
fn run_clean_filters_or_inherits_the_environment() {
    if std::env::var_os("JIN_ZIT_LISTED").as_deref() != Some("listed-value".as_ref()) {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "run_clean_filters_or_inherits_the_environment"])
            .env("JIN_ZIT_LISTED", "listed-value")
            .env("JIN_ZIT_UNLISTED", "unlisted-value")
            .output().unwrap();
        assert!(output.status.success(), "{output:?}");
        assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"), "{output:?}");
        return;
    }

    let mut keep = vec!["PATH".into(), "JIN_ZIT_LISTED".into()];
    // On Windows the allowlist also keeps the variables cmd uses to find and run commands, so the list under test is
    // the only difference between the two runs.
    if cfg!(windows) {
        keep.extend(["SYSTEMROOT".into(), "COMSPEC".into(), "PATHEXT".into()]);
    }
    for (name, clean, expected) in [
        ("allowlist", CleanRun { keep_env: Some(keep), ..CleanRun::default() }, "listed-value\nunset\nown-value\n"),
        ("inherit", CleanRun::default(), "listed-value\nunlisted-value\nown-value\n"),
    ] {
        let dir = TempDir::new();
        // One IF per batch line: in cmd an ELSE clause takes the rest of its line, so IFs joined by `&` would run only the first when its variable is set.
        let mut cmd = if cfg!(windows) {
            common::batch(
                &dir,
                "show_env",
                &[
                    "if defined JIN_ZIT_LISTED (echo %JIN_ZIT_LISTED%) else (echo unset)",
                    "if defined JIN_ZIT_UNLISTED (echo %JIN_ZIT_UNLISTED%) else (echo unset)",
                    "if defined JIN_ZIT_OWN (echo %JIN_ZIT_OWN%) else (echo unset)",
                ],
            )
        } else {
            shell(
                "printf '%s\\n' \"${JIN_ZIT_LISTED-unset}\" \"${JIN_ZIT_UNLISTED-unset}\" \"${JIN_ZIT_OWN-unset}\"",
                "",
            )
        };
        cmd.cwd = Some(dir.0.clone());
        cmd.env.push(("JIN_ZIT_OWN".into(), "own-value".into()));
        let report = run_clean(&spec(cmd, &dir), &clean);
        assert_eq!(report.outcome, Outcome::Exited { code: 0 }, "{name}");
        assert_eq!(unix_text(&fs::read_to_string(dir.path("output.log")).unwrap()), expected, "{name}");
    }
}
