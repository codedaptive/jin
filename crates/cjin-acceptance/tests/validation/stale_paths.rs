// codechi:test validation

use super::trial2::counting_ting;
use super::*;
use serde_json::Value;
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::thread;
use std::time::{Duration, Instant};

const ONE_WAIT: Duration = Duration::from_secs(300);
const SLACK: Duration = Duration::from_secs(30);
const FIRST_ANSWER: Duration = Duration::from_secs(10);

struct Answer {
    code: Option<i32>,
    stdout: String,
    text: String,
}

struct Measured {
    daemon: String,
    tracked: String,
    polls: usize,
    status_before: Answer,
    checkpoint_before: Answer,
    status_after: Answer,
    checkpoint_after: Answer,
    exit: Option<i32>,
    said: String,
    report: Option<Value>,
    elapsed: Duration,
    calls: String,
}

impl Measured {
    fn count(&self, verb: &str) -> usize {
        self.calls.lines().filter(|l| l.split(' ').next() == Some(verb)).count()
    }

    fn named(&self, path: &str) -> bool {
        self.checkpoint_before.text.contains(path) || self.status_before.text.contains(path)
    }

    fn widened(&self) -> bool {
        self.report.as_ref().is_some_and(|r| !r["wide"].is_null()) || self.said.contains("full set")
    }

    fn waited(&self) -> bool {
        self.count("status") > 1
    }

    fn looped(&self) -> bool {
        self.elapsed > ONE_WAIT + SLACK
    }

    fn fresh_after(&self) -> bool {
        self.checkpoint_after.code == Some(2) || fresh(&self.checkpoint_after.stdout)
    }

    fn missing_index(&self) -> bool {
        self.said.contains("nothing indexed under") || self.said.contains("has no index of this folder")
    }

    fn store_schema(&self) -> bool {
        self.said.contains("unknown schema") || self.said.contains("store not ready")
    }

    fn record(&self, case: &str, path: &str, spec: &[(&str, Option<bool>)]) -> String {
        let mut t = String::new();
        let _ = writeln!(t, "case: {case}\npath: {path}\ngit ls-files -t: {}", self.tracked);
        let _ = writeln!(t, "ting daemon (scratch):\n{}", self.daemon.trim());
        let _ = writeln!(t, "checkpoint polls before ting named the path: {}", self.polls);
        let _ = writeln!(t, "ting status before jin: exit {:?}\n{}", self.status_before.code, self.status_before.text.trim());
        let _ = writeln!(t, "ting checkpoint before jin: exit {:?}\n{}", self.checkpoint_before.code, self.checkpoint_before.text.trim());
        let _ = writeln!(t, "ting names the path before jin: {}", self.named(path));
        let _ = writeln!(t, "jin exit: {:?}\njin elapsed: {:.1} s", self.exit, self.elapsed.as_secs_f64());
        let _ = writeln!(t, "ting calls by jin: status {}, checkpoint {}, sync {}, index {}",
            self.count("status"), self.count("checkpoint"), self.count("sync"), self.count("index"));
        let _ = writeln!(t, "ting call log:\n{}", self.calls.trim());
        let ran = self.report.as_ref().map(|r| r["ran"].clone()).unwrap_or(Value::Null);
        let _ = writeln!(t, "jin ran: {ran}\nwidened: {}\nwaited: {}\njin elapsed past 300 s plus the 30 s process allowance: {}",
            self.widened(), self.waited(), self.looped());
        let _ = writeln!(t, "jin names the path: {}", self.said.contains(path));
        let _ = writeln!(t, "ting status after jin: exit {:?}\n{}", self.status_after.code, self.status_after.text.trim());
        let _ = writeln!(t, "ting checkpoint after jin: exit {:?}\n{}", self.checkpoint_after.code, self.checkpoint_after.text.trim());
        let _ = writeln!(t, "ting fresh after jin exited: {}", self.fresh_after());
        let _ = writeln!(t, "ting index missing: {}\njin store schema: {}", self.missing_index(), self.store_schema());
        let _ = writeln!(t, "jin said:\n{}", self.said.trim());
        if spec.iter().any(|(_, met)| met.is_none()) {
            let _ = writeln!(t, "Ting did not name the path; the catch-up and ting-not-ready marks were not checked");
        }
        for (line, met) in spec {
            let result = match met {
                Some(true) => "met",
                Some(false) => "broken",
                None => "not checked: Ting did not name the path",
            };
            let _ = writeln!(t, "SPEC {line}: {result}");
        }
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/fixtures/m18-t3");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(format!("{case}.txt")), &t).unwrap();
        eprintln!("{t}");
        t
    }
}

fn fresh(stdout: &str) -> bool {
    serde_json::from_str::<Value>(stdout).is_ok_and(|v| {
        v["fresh"].as_bool() == Some(true) && v["pending"].as_u64().unwrap_or(0) == 0
    })
}

fn answer(out: Output) -> Answer {
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let text = format!("{stdout}{}", String::from_utf8_lossy(&out.stderr));
    Answer { code: out.status.code(), stdout, text }
}

fn ask(repo: &Repo, verb: &str) -> Answer {
    answer(repo.ting().arg(verb).arg("--json").arg(&repo.root).output().unwrap())
}

fn measure(repo: &Repo, path: &str) -> Measured {
    let daemon = answer(repo.ting().arg("daemon").output().unwrap()).text;
    let tracked = git_t(repo, path);
    let start = Instant::now();
    let mut polls = 1;
    let mut checkpoint_before = ask(repo, "checkpoint");
    while !checkpoint_before.text.contains(path) && start.elapsed() < FIRST_ANSWER {
        thread::sleep(Duration::from_millis(250));
        checkpoint_before = ask(repo, "checkpoint");
        polls += 1;
    }
    let status_before = ask(repo, "status");
    let (script, log) = counting_ting(repo);
    let start = Instant::now();
    let out = repo.cjin_as_is(&["prove", "--level", "zut", "--json"]).env("CJIN_CCTING", &script).output().unwrap();
    let elapsed = start.elapsed();
    let said = answer(out.clone()).text;
    Measured {
        daemon, tracked, polls, status_before, checkpoint_before,
        exit: out.status.code(),
        said,
        report: serde_json::from_slice(&out.stdout).ok(),
        elapsed,
        calls: fs::read_to_string(&log).unwrap_or_default(),
        status_after: ask(repo, "status"),
        checkpoint_after: ask(repo, "checkpoint"),
    }
}

fn git_t(repo: &Repo, path: &str) -> String {
    let out = Command::new("git").current_dir(&repo.root).args(["ls-files", "-t", "--", path]).output().unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn sample_with(path: &str) -> Repo {
    let repo = Python.sample();
    repo.write(path, "def extra():\n    return 2\n");
    repo.record(1);
    repo
}

fn stale_case(case: &str, path: &str, tracked: &str, m: &Measured) {
    let refused = m.exit == Some(4) && m.said.contains("Ting not ready, nothing run") && m.said.contains("Ting's index is stale");
    let (sync, index) = (m.count("sync"), m.count("index"));
    let recommended = serde_json::from_str::<Value>(&m.status_before.stdout)
        .is_ok_and(|v| v["index"]["reindexRecommended"].as_bool() == Some(true));
    let one_catch_up = if recommended { index == 1 && sync <= 1 } else { sync == 1 && index == 0 };
    let ended_per_spec = (refused && m.waited()) || (m.exit == Some(0) && one_catch_up && m.fresh_after());
    let bounded = !m.looped();
    let not_widened = !m.widened();
    let kept_apart = !m.missing_index() && !m.store_schema();
    let record = m.record(case, path, &[
        ("7.7 l.748-754 asks Ting once to catch up (one ccting sync; one ccting index only when Ting recommends a full reindex, read from the status before Jin ran)", m.named(path).then_some(one_catch_up)),
        ("7.7 l.758-760, 774, 782-783, 799 stale after the wait is ting-not-ready exit 4, never a stop on the first answer", m.named(path).then_some(ended_per_spec)),
        ("7.7 l.767-769 and wait table l.1682 one wait of at most 300 s: checked only as jin elapsed within 300 s plus 30 s process allowance, the wait itself not timed", Some(bounded)),
        ("7.8 l.838-842 never widens", Some(not_widened)),
        ("7.7 l.795-797 kept apart from a missing index; 7.8 l.846-848 from the store", Some(kept_apart)),
    ]);
    assert_eq!(m.tracked, tracked, "premise: git ls-files -t {path}\n{record}");
    if m.named(path) {
        assert!(one_catch_up, "Ting named {path} stale and Jin did not catch it up once (SPEC 7.7 l.748-754)\n{record}");
        assert!(ended_per_spec, "Ting named {path} stale and Jin neither refused after the wait with ting-not-ready exit 4 nor ended fresh after one catch-up (SPEC 7.7 l.758-760, 799)\n{record}");
    }
}

#[test]
fn m18_t3_a_tracked_file_deleted_from_the_working_tree() {
    let path = "lib/extra.py";
    let repo = sample_with(path);
    fs::remove_file(repo.root.join(path)).unwrap();
    stale_case("a-deleted", path, &format!("H {path}"), &measure(&repo, path));
}

#[test]
fn m18_t3_b_a_file_removed_with_git_rm() {
    let path = "lib/extra.py";
    let repo = sample_with(path);
    repo.git(&["rm", "-q", path]);
    stale_case("b-git-rm", path, "", &measure(&repo, path));
}

#[test]
fn m18_t3_c_a_path_outside_the_sparse_cone() {
    let path = "left/extra.py";
    let repo = sample_with(path);
    repo.git(&["sparse-checkout", "set", "--cone", "suite"]);
    let m = measure(&repo, path);
    let left_out = m.tracked == format!("S {path}");
    let passed_over = m.exit == Some(0) && !m.said.contains("Ting's index is stale");
    let no_catch_up = m.count("sync") == 0 && m.count("index") == 0;
    let not_widened = !m.widened();
    let kept_apart = !m.missing_index() && !m.store_schema();
    let record = m.record("c-sparse", path, &[
        ("4.9 l.294 left out (git ls-files -t marks it S)", Some(left_out)),
        ("4.9 l.304-308 and 7.7 l.809-813 passed over, the run goes on", Some(passed_over)),
        ("4.9 l.305 and 7.7 l.809-810 no catch-up asked for it", Some(no_catch_up)),
        ("7.8 l.838-842 never widens", Some(not_widened)),
        ("7.7 l.795-797 kept apart from a missing index; 7.8 l.846-848 from the store", Some(kept_apart)),
    ]);
    assert!(left_out, "premise: git marks {path} left out\n{record}");
}
