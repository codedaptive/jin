// codechi:test zit
mod common;

use common::{shell, unix_text, TempDir};
use procio::{run_clean, CleanRun, Cmd, Outcome, RunSpec};
use std::fs;
use std::time::Duration;

fn spec(mut cmd: Cmd, dir: &TempDir) -> RunSpec {
    cmd.cwd = Some(dir.0.clone());
    let mut spec = RunSpec::new(cmd, dir.path("output.log"));
    spec.stderr_log = Some(dir.path("stderr.log"));
    // Windows: the stderr-only writer is one ping printing a reply about once a second, so the tree's CPU stays under
    // Hung's 1% rule and 10 s leaves room for its start-up to slide out of the window. Unix: that writer ticks every
    // 0.2 s, but it forks `sleep` each tick and a loaded machine can starve it for a second or more, so 5 s.
    spec.hang_window = Duration::from_secs(if cfg!(windows) { 10 } else { 5 });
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
            "i=0; while [ $i -lt 40 ]; do echo tick >&2; sleep 0.2; i=$((i+1)); done",
            "ping -n 30 127.0.0.1 1>&2",
        ),
        &dir,
    );
    // The run outlasts the window, so without counting stderr growth the empty log would make it Hung.
    assert_eq!(run_clean(&run_spec, &CleanRun::default()).outcome, Outcome::Exited { code: 0 });
}
