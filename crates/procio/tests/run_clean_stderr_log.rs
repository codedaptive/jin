mod common;

use common::{shell, unix_text, TempDir};
use procio::{run_clean, CleanRun, Cmd, Outcome, RunSpec};
use std::fs;
use std::time::Duration;

fn spec(mut cmd: Cmd, dir: &TempDir) -> RunSpec {
    cmd.cwd = Some(dir.0.clone());
    let mut spec = RunSpec::new(cmd, dir.path("output.log"));
    spec.stderr_log = Some(dir.path("stderr.log"));
    // Windows ping ticks about once a second, so its hang window must be wider.
    spec.hang_window = Duration::from_secs(if cfg!(windows) { 3 } else { 1 });
    spec.limit = None;
    spec.tick = Duration::from_millis(100);
    spec.alive_every = None;
    spec
}

#[test]
fn stdout_alone_reaches_the_log_with_stderr_noise() {
    let dir = TempDir::new();
    let run_spec = spec(shell("echo noise >&2; echo 1.2.3", "(echo noise)1>&2& echo 1.2.3"), &dir);
    let report = run_clean(&run_spec, &CleanRun::default());
    assert_eq!(report.outcome, Outcome::Exited { code: 0 });
    assert_eq!(unix_text(&fs::read_to_string(dir.path("output.log")).unwrap()), "1.2.3\n");
    assert_eq!(unix_text(&fs::read_to_string(dir.path("stderr.log")).unwrap()), "noise\n");
}

#[test]
fn stderr_only_writer_is_not_hung() {
    let dir = TempDir::new();
    let run_spec = spec(
        shell(
            "for i in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15; do echo tick >&2; sleep 0.2; done",
            "for %i in (1 2 3 4 5) do @((echo tick)1>&2&ping -n 2 127.0.0.1 >nul)",
        ),
        &dir,
    );
    // Without counting stderr growth, the empty log would make the run Hung past the window.
    assert_eq!(run_clean(&run_spec, &CleanRun::default()).outcome, Outcome::Exited { code: 0 });
}
