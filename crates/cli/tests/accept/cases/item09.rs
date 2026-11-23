//! Item 9: a run that goes silent and idle is stopped as `hung`, with every process under it gone.
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use crate::support::{new_repo, receipt_files, run_case, spawn_tn, wait_ran, Heartbeat};

/// A command check whose shell starts a sleep that prints nothing and uses no CPU, writes both process ids to
/// $TN_ACCEPT_PIDS, and waits for it.
const CHECK_FILE: &str = r#"[[check]]
id = "idle"
kind = "command"
run = ["sh", "-c", "sleep 100000 & echo $$ $! > \"$TN_ACCEPT_PIDS\"; wait"]
"#;

/// The text every process the check started has in its command line; nothing else on the machine is killed.
const OURS: &str = "sleep 100000";

/// The inner tn run's idle window is the spec's 600 s plus 15 s of grace before the kill, with no setting to shorten
/// it; the rest is room for the build-free start and the report.
const TN_LIMIT: Duration = Duration::from_secs(1200);

/// How often the case says it is alive while it waits. The outer tn that runs accept applies the same hang rule to
/// this test process, so a line on the test process's own stderr every minute, well inside its 600 s window, keeps it
/// from seeing accept as silent; only the inner run stays silent. Written to stderr directly so libtest's capture does
/// not hide it.
const BEAT: Duration = Duration::from_secs(60);

#[test]
#[ignore = "acceptance: make accept"]
fn item_09_an_idle_run_is_stopped_as_hung() {
    run_case(9, |w, c| {
        // The empty lib is there only so the repository is a crate cargo can make a lockfile for.
        let repo = new_repo(w, "nine", &[("tensile.toml", CHECK_FILE), ("src/lib.rs", "")]);
        // Kills what the check started on every way out of this body, a panic included.
        let _reaper = Reaper { pids: &w.pids };
        let ran = {
            let _beat = Heartbeat::start(
                BEAT,
                "accept item 09: waiting for tn to stop its idle check as hung".to_string(),
                io::stderr(),
            );
            wait_ran(spawn_tn(w, &repo, &["run"]), TN_LIMIT)
        };
        c.check(ran.code == Some(5), &format!("tn run exits 5 (hung), saw {}", ran.shown()));
        c.check(ran.stdout.contains("hung"), &format!("stdout says hung, saw {}", ran.shown()));

        let pids = recorded(&w.pids);
        c.check(pids.len() == 2, &format!("the check wrote its shell's and its sleep's pids, saw {pids:?}"));
        let alive: Vec<&String> = pids.iter().filter(|pid| alive(pid)).collect();
        c.check(alive.is_empty(), &format!("no process the check started is alive, saw alive {alive:?} of {pids:?}"));

        let files = receipt_files(&repo, "idle");
        let texts: Vec<String> = files.iter().map(|f| fs::read_to_string(f).unwrap_or_default()).collect();
        c.check(
            texts.len() == 1 && texts[0].contains("hung"),
            &format!("one receipt in validation/tensile/idle/ that says hung, saw {} files", texts.len()),
        );
    });
}

/// Kills, when dropped, each recorded process that is still alive and is the check's own.
struct Reaper<'a> {
    pids: &'a Path,
}

impl Drop for Reaper<'_> {
    fn drop(&mut self) {
        for pid in recorded(self.pids).iter().filter(|pid| ours(pid)) {
            let _ = Command::new("kill").args(["-9", pid]).status();
        }
    }
}

/// The process ids in the pids file ([] when the check never wrote it).
fn recorded(pids: &Path) -> Vec<String> {
    fs::read_to_string(pids).unwrap_or_default().split_whitespace().map(str::to_string).collect()
}

/// `kill -0` succeeds: a process with that id exists.
fn alive(pid: &str) -> bool {
    Command::new("kill").args(["-0", pid]).output().is_ok_and(|out| out.status.success())
}

/// The process with that id is alive and is one the check started, not a later process that reused the id.
fn ours(pid: &str) -> bool {
    Command::new("ps")
        .args(["-o", "command=", "-p", pid])
        .output()
        .is_ok_and(|out| String::from_utf8_lossy(&out.stdout).contains(OURS))
}
