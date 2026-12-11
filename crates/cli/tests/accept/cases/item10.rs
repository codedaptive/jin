//! Item 10: if ccjin is killed part-way there is no receipt, and the next run on that machine is a full run. Two
//! callers at once in one folder make one run and get one answer.
use std::fs;
use std::path::Path;
use std::process::{Child, Command};
use std::thread;
use std::time::{Duration, Instant};

use crate::support::{ccjin, command_line, marks, new_repo, receipt_files, receipt_id, run_case, spawn_ccjin, wait_ran};
use crate::support::{write_file, Ran, World};

/// The check's shell writes its pid to $CCJIN_ACCEPT_PIDS, marks `started`, sleeps so ccjin can be killed mid-run,
/// runs the tests and marks `done`.
#[cfg(not(windows))]
const CHECK_FILE: &str = r#"[[check]]
id = "slow"
runner = "cargo"
run = ["sh", "-c", "echo $$ >> \"$CCJIN_ACCEPT_PIDS\"; echo started >> \"$CCJIN_ACCEPT_MARK\"; sleep 3; cargo test; echo done >> \"$CCJIN_ACCEPT_MARK\""]
"#;

/// Windows' form, with PowerShell for sh.
#[cfg(windows)]
const CHECK_FILE: &str = r#"[[check]]
id = "slow"
runner = "cargo"
run = ["powershell", "-NoProfile", "-Command", "$PID | Out-File -Append -Encoding ascii $env:CCJIN_ACCEPT_PIDS; 'started' | Out-File -Append -Encoding ascii $env:CCJIN_ACCEPT_MARK; Start-Sleep -Seconds 3; cargo test; 'done' | Out-File -Append -Encoding ascii $env:CCJIN_ACCEPT_MARK"]
"#;

const LIB: &str = "#[test]\nfn t_pass() {\n    assert_eq!(1 + 1, 2);\n}\n";
/// The same test with a new function beside it: new covered code, so a new key.
const LIB_EDITED: &str = "pub fn two() -> u32 {\n    2\n}\n\n#[test]\nfn t_pass() {\n    assert_eq!(1 + 1, 2);\n}\n";

/// The text in the check's own shell's command line; a process without it is not killed.
const OURS: &str = "CCJIN_ACCEPT_MARK";
/// Room for a first build of a small crate at heavy load.
const MARK_LIMIT: Duration = Duration::from_secs(600);
/// A backstop only, past ccjin's own 615 s hang stop and a cold build at heavy load: a working run is never cut.
const CCJIN_LIMIT: Duration = Duration::from_secs(1800);

#[test]
#[ignore = "acceptance: make accept"]
fn item_10_a_killed_run_leaves_nothing_and_two_callers_share_one_run() {
    run_case(10, |w, c| {
        let repo = new_repo(w, "ten", &[("jin.toml", CHECK_FILE), ("src/lib.rs", LIB)]);
        // Kills the check's shells and everything under them on every way out of this body, a panic included.
        let _reaper = Reaper { pids: &w.pids };
        let mut child = spawn_ccjin(w, &repo, &["run"]);
        let started = started_or_exited(w, &mut child);
        let killed = wait_ran(child, Duration::ZERO);
        c.check(started, &format!("the check's command marks started while ccjin runs, saw {}", killed.shown()));
        // On unix the check outlives the killed ccjin (the kill reaches ccjin alone); the case waits for it to finish.
        #[cfg(not(windows))]
        if started {
            let done = crate::support::wait_for_mark(w, "done", 1, MARK_LIMIT);
            let limit = MARK_LIMIT.as_secs();
            c.check(done, &format!("the command ccjin left behind marks done within {limit} s, saw marks {:?}", marks(w)));
        }
        // On Windows procio runs the check in a job object that ends it with ccjin: its shell is gone.
        #[cfg(windows)]
        if started {
            let recorded = fs::read_to_string(&w.pids).unwrap_or_default();
            let left = shells_left(&w.pids);
            let gone = !recorded.trim().is_empty() && left.is_empty();
            let recorded: Vec<&str> = recorded.split_whitespace().collect();
            let saw = format!("saw recorded {recorded:?}, alive {left:?}");
            c.check(gone, &format!("the check's shell pid is recorded and the job object ends it within 30 s, {saw}"));
        }
        let left = receipt_files(&repo, "slow");
        c.check(left.is_empty(), &format!("no receipt in validation/jin/slow/ after ccjin was killed, saw {left:?}"));

        let ran = ccjin(w, &repo, &["run"]);
        c.check(ran.code == Some(0), &format!("the next ccjin run exits 0, saw {}", ran.shown()));
        let n = count(&marks(w), "started");
        c.check(n == 2, &format!("the next run is a full run (started count 2), saw {n}"));
        let files = receipt_files(&repo, "slow");
        c.check(files.len() == 1, &format!("one receipt in validation/jin/slow/, saw {files:?}"));

        write_file(&repo, "src/lib.rs", LIB_EDITED);
        let (a, b) = (spawn_ccjin(w, &repo, &["run"]), spawn_ccjin(w, &repo, &["run"]));
        let (a, b) = both(a, b);
        c.check(a.code == Some(0), &format!("the first of two callers exits 0, saw {}", a.shown()));
        c.check(b.code == Some(0), &format!("the second of two callers exits 0, saw {}", b.shown()));
        let n = count(&marks(w), "started");
        c.check(n == 3, &format!("two callers make one run (started count 3), saw {n}"));
        let files = receipt_files(&repo, "slow");
        c.check(files.len() == 1, &format!("one receipt in validation/jin/slow/, saw {files:?}"));
        if let [file] = files.as_slice() {
            let id = receipt_id(file);
            let named = a.stdout.contains(&id) && b.stdout.contains(&id);
            c.check(named, &format!("both callers name receipt {id}, saw {} and {}", a.shown(), b.shown()));
        }
    });
}

/// Waits until the marks file has a `started` line (true) or ccjin exits first or the limit passes (false).
fn started_or_exited(w: &World, child: &mut Child) -> bool {
    let begun = Instant::now();
    while begun.elapsed() < MARK_LIMIT {
        if count(&marks(w), "started") >= 1 {
            return true;
        }
        if !matches!(child.try_wait(), Ok(None)) {
            return false;
        }
        thread::sleep(Duration::from_millis(50));
    }
    false
}

/// Waits for two ccjin calls side by side, each read on its own thread so neither's pipes fill while the other runs.
fn both(a: Child, b: Child) -> (Ran, Ran) {
    let second = thread::spawn(move || wait_ran(b, CCJIN_LIMIT));
    let first = wait_ran(a, CCJIN_LIMIT);
    (first, second.join().expect("the second caller's wait"))
}

/// How long the job object may take to end the check after ccjin is killed.
#[cfg(windows)]
const GONE_LIMIT: Duration = Duration::from_secs(30);

/// The recorded shell pids whose process is still alive once GONE_LIMIT has passed; [] as soon as none is.
#[cfg(windows)]
fn shells_left(pids: &Path) -> Vec<String> {
    let begun = Instant::now();
    loop {
        let shells = fs::read_to_string(pids).unwrap_or_default();
        let left: Vec<String> =
            shells.split_whitespace().filter(|pid| !command_line(pid).is_empty()).map(str::to_string).collect();
        if left.is_empty() || begun.elapsed() >= GONE_LIMIT {
            return left;
        }
        thread::sleep(Duration::from_millis(200));
    }
}

fn count(text: &str, line: &str) -> usize {
    text.lines().filter(|l| *l == line).count()
}

/// Kills, when dropped, each recorded shell that is still alive and is the check's own, with everything under it.
struct Reaper<'a> {
    pids: &'a Path,
}

impl Drop for Reaper<'_> {
    fn drop(&mut self) {
        let shells = fs::read_to_string(self.pids).unwrap_or_default();
        for shell in shells.split_whitespace().filter(|pid| command_line(pid).contains(OURS)) {
            kill_tree(shell);
        }
    }
}

#[cfg(not(windows))]
fn kill_tree(shell: &str) {
    // The whole tree is listed before any kill: a killed parent's children move to init and drop out of it.
    let mut tree = vec![shell.to_string()];
    let mut at = 0;
    while let Some(pid) = tree.get(at).cloned() {
        tree.extend(children(&pid));
        at += 1;
    }
    let _ = Command::new("kill").arg("-9").args(&tree).status();
}

/// taskkill's /T ends the process and every process it started.
#[cfg(windows)]
fn kill_tree(shell: &str) {
    let _ = Command::new("taskkill").args(["/F", "/T", "/PID", shell]).status();
}

/// Cleanup only: the pids of pid's children, for kill_tree in the Reaper's drop; no assertion reads it, so pgrep
/// missing or failing leaves the children running and fails nothing.
#[cfg(not(windows))]
fn children(pid: &str) -> Vec<String> {
    let out = Command::new("pgrep").args(["-P", pid]).output();
    out.map(|o| String::from_utf8_lossy(&o.stdout).split_whitespace().map(str::to_string).collect()).unwrap_or_default()
}
