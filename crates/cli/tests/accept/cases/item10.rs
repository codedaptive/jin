//! Item 10: if tn is killed part-way there is no receipt, and the next run on that machine is a full run. Two callers
//! at once in one folder make one run and get one answer.
use std::fs;
use std::path::Path;
use std::process::{Child, Command};
use std::thread;
use std::time::{Duration, Instant};

use crate::support::{marks, new_repo, receipt_files, receipt_id, run_case, spawn_tn, tn, wait_for_mark, wait_ran};
use crate::support::{write_file, Ran, World};

/// The check's shell writes its pid to $TN_ACCEPT_PIDS, marks `started`, sleeps so tn can be killed mid-run, runs the
/// tests and marks `done`.
const CHECK_FILE: &str = r#"[[check]]
id = "slow"
runner = "cargo"
run = ["sh", "-c", "echo $$ >> \"$TN_ACCEPT_PIDS\"; echo started >> \"$TN_ACCEPT_MARK\"; sleep 3; cargo test; echo done >> \"$TN_ACCEPT_MARK\""]
"#;

const LIB: &str = "#[test]\nfn t_pass() {\n    assert_eq!(1 + 1, 2);\n}\n";
/// The same test with a new function beside it: new covered code, so a new key.
const LIB_EDITED: &str = "pub fn two() -> u32 {\n    2\n}\n\n#[test]\nfn t_pass() {\n    assert_eq!(1 + 1, 2);\n}\n";

/// The text in the check's own shell's command line; a process without it is not killed.
const OURS: &str = "TN_ACCEPT_MARK";
/// Room for a first build of a small crate and its tests.
const MARK_LIMIT: Duration = Duration::from_secs(120);
const TN_LIMIT: Duration = Duration::from_secs(300);

#[test]
#[ignore = "acceptance: make accept"]
fn item_10_a_killed_run_leaves_nothing_and_two_callers_share_one_run() {
    run_case(10, |w, c| {
        let repo = new_repo(w, "ten", &[("tensile.toml", CHECK_FILE), ("src/lib.rs", LIB)]);
        // Kills the check's shells and everything under them on every way out of this body, a panic included.
        let _reaper = Reaper { pids: &w.pids };
        let mut child = spawn_tn(w, &repo, &["run"]);
        let started = started_or_exited(w, &mut child);
        let killed = wait_ran(child, Duration::ZERO);
        c.check(started, &format!("the check's command marks started while tn runs, saw {}", killed.shown()));
        if started {
            let done = wait_for_mark(w, "done", 1, MARK_LIMIT);
            c.check(done, &format!("the command tn left behind marks done within 120 s, saw marks {:?}", marks(w)));
        }
        let left = receipt_files(&repo, "slow");
        c.check(left.is_empty(), &format!("no receipt in validation/tensile/slow/ after tn was killed, saw {left:?}"));

        let ran = tn(w, &repo, &["run"]);
        c.check(ran.code == Some(0), &format!("the next tn run exits 0, saw {}", ran.shown()));
        let n = count(&marks(w), "started");
        c.check(n == 2, &format!("the next run is a full run (started count 2), saw {n}"));
        let files = receipt_files(&repo, "slow");
        c.check(files.len() == 1, &format!("one receipt in validation/tensile/slow/, saw {files:?}"));

        write_file(&repo, "src/lib.rs", LIB_EDITED);
        let (a, b) = (spawn_tn(w, &repo, &["run"]), spawn_tn(w, &repo, &["run"]));
        let (a, b) = both(a, b);
        c.check(a.code == Some(0), &format!("the first of two callers exits 0, saw {}", a.shown()));
        c.check(b.code == Some(0), &format!("the second of two callers exits 0, saw {}", b.shown()));
        let n = count(&marks(w), "started");
        c.check(n == 3, &format!("two callers make one run (started count 3), saw {n}"));
        let files = receipt_files(&repo, "slow");
        c.check(files.len() == 1, &format!("one receipt in validation/tensile/slow/, saw {files:?}"));
        if let [file] = files.as_slice() {
            let id = receipt_id(file);
            let named = a.stdout.contains(&id) && b.stdout.contains(&id);
            c.check(named, &format!("both callers name receipt {id}, saw {} and {}", a.shown(), b.shown()));
        }
    });
}

/// Waits until the marks file has a `started` line (true) or tn exits first or the limit passes (false).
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

/// Waits for two tn calls side by side, each read on its own thread so neither's pipes fill while the other runs.
fn both(a: Child, b: Child) -> (Ran, Ran) {
    let second = thread::spawn(move || wait_ran(b, TN_LIMIT));
    let first = wait_ran(a, TN_LIMIT);
    (first, second.join().expect("the second caller's wait"))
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
        for shell in shells.split_whitespace().filter(|pid| ours(pid)) {
            // The whole tree is listed before any kill: a killed parent's children move to init and drop out of it.
            let mut tree = vec![shell.to_string()];
            let mut at = 0;
            while let Some(pid) = tree.get(at).cloned() {
                tree.extend(children(&pid));
                at += 1;
            }
            let _ = Command::new("kill").arg("-9").args(&tree).status();
        }
    }
}

fn children(pid: &str) -> Vec<String> {
    let out = Command::new("pgrep").args(["-P", pid]).output();
    out.map(|o| String::from_utf8_lossy(&o.stdout).split_whitespace().map(str::to_string).collect()).unwrap_or_default()
}

/// The process with that id is alive and is the check's shell, not a later process that reused the id.
fn ours(pid: &str) -> bool {
    Command::new("ps")
        .args(["-o", "command=", "-p", pid])
        .output()
        .is_ok_and(|out| String::from_utf8_lossy(&out.stdout).contains(OURS))
}
