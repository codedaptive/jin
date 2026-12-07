//! Item 9: a run that goes silent and idle is stopped as `hung`, with every process under it gone.
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use crate::support::{command_line, new_repo, receipt_files, run_case, spawn_ccjin, wait_ran, Heartbeat};

/// A command check with a 5 s idle window whose shell starts a sleep that prints nothing and uses no CPU, writes both
/// process ids to $CCJIN_ACCEPT_PIDS, and waits for it.
#[cfg(not(windows))]
const CHECK_FILE: &str = r#"[[check]]
id = "idle"
kind = "command"
idle = 5
run = ["sh", "-c", "sleep 100000 & echo $$ $! > \"$CCJIN_ACCEPT_PIDS\"; wait"]
"#;

/// Windows' form: PowerShell starts a second PowerShell that only sleeps, in the same console so it opens no window,
/// writes its own and the sleeper's ids, and waits for the sleeper. The check's idle window is 5 s, as on unix.
#[cfg(windows)]
const CHECK_FILE: &str = r#"[[check]]
id = "idle"
kind = "command"
idle = 5
run = ["powershell", "-NoProfile", "-Command", "$p = Start-Process powershell -ArgumentList '-NoProfile','-Command','Start-Sleep -Seconds 100000' -NoNewWindow -PassThru; ($PID, $p.Id) -join ' ' | Out-File -Encoding ascii $env:CCJIN_ACCEPT_PIDS; Wait-Process -Id $p.Id"]
"#;

/// The text every process the check started has in its command line; nothing else on the machine is killed.
#[cfg(not(windows))]
const OURS: &str = "sleep 100000";
#[cfg(windows)]
const OURS: &str = "Start-Sleep -Seconds 100000";

/// The check sets `idle = 5`, so the inner ccjin run's idle window is 5 s plus 15 s of grace before the kill; the rest
/// is room for the build-free start and the report.
const CCJIN_LIMIT: Duration = Duration::from_secs(120);

/// How often the case says it is alive while it waits. The outer ccjin that runs accept applies the same hang rule to
/// this test process, so a line on the test process's own stderr every minute, well inside its 600 s window, keeps it
/// from seeing accept as silent; only the inner run stays silent. Written to stderr directly so libtest's capture does
/// not hide it.
const BEAT: Duration = Duration::from_secs(60);

#[test]
#[ignore = "acceptance: make accept"]
fn item_09_an_idle_run_is_stopped_as_hung() {
    run_case(9, |w, c| {
        // The empty lib is there only so the repository is a crate cargo can make a lockfile for.
        let repo = new_repo(w, "nine", &[("jin.toml", CHECK_FILE), ("src/lib.rs", "")]);
        // Kills what the check started on every way out of this body, a panic included.
        let _reaper = Reaper { pids: &w.pids };
        let ran = {
            let _beat = Heartbeat::start(
                BEAT,
                "accept item 09: waiting for ccjin to stop its idle check as hung".to_string(),
                io::stderr(),
            );
            wait_ran(spawn_ccjin(w, &repo, &["run"]), CCJIN_LIMIT)
        };
        c.check(ran.code == Some(5), &format!("ccjin run exits 5 (hung), saw {}", ran.shown()));
        c.check(ran.stdout.contains("hung"), &format!("stdout says hung, saw {}", ran.shown()));

        let pids = recorded(&w.pids);
        c.check(pids.len() == 2, &format!("the check wrote its shell's and its sleep's pids, saw {pids:?}"));
        let alive: Vec<&String> = pids.iter().filter(|pid| alive(pid)).collect();
        c.check(alive.is_empty(), &format!("no process the check started is alive, saw alive {alive:?} of {pids:?}"));

        let files = receipt_files(&repo, "idle");
        let texts: Vec<String> = files.iter().map(|f| fs::read_to_string(f).unwrap_or_default()).collect();
        c.check(
            texts.len() == 1 && texts[0].contains("hung"),
            &format!("one receipt in validation/jin/idle/ that says hung, saw {} files", texts.len()),
        );
    });
}

/// Kills, when dropped, each recorded process that is still alive and is the check's own.
struct Reaper<'a> {
    pids: &'a Path,
}

impl Drop for Reaper<'_> {
    fn drop(&mut self) {
        for pid in recorded(self.pids).iter().filter(|pid| command_line(pid).contains(OURS)) {
            let _ = kill(pid).status();
        }
    }
}

#[cfg(not(windows))]
fn kill(pid: &str) -> Command {
    let mut cmd = Command::new("kill");
    cmd.args(["-9", pid]);
    cmd
}

#[cfg(windows)]
fn kill(pid: &str) -> Command {
    let mut cmd = Command::new("taskkill");
    cmd.args(["/F", "/PID", pid]);
    cmd
}

/// The process ids in the pids file ([] when the check never wrote it).
fn recorded(pids: &Path) -> Vec<String> {
    fs::read_to_string(pids).unwrap_or_default().split_whitespace().map(str::to_string).collect()
}

/// `kill -0` succeeds: a process with that id exists.
#[cfg(not(windows))]
fn alive(pid: &str) -> bool {
    Command::new("kill").args(["-0", pid]).output().is_ok_and(|out| out.status.success())
}

/// tasklist lists a process with that id: its CSV row holds the id quoted; with none, it prints only a message.
#[cfg(windows)]
fn alive(pid: &str) -> bool {
    let out = Command::new("tasklist").args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"]).output();
    out.is_ok_and(|out| String::from_utf8_lossy(&out.stdout).contains(&format!("\"{pid}\"")))
}
