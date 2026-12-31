// codechi:test validation
//! Measure whether two worktrees of one throwaway repository sharing one Jin store answer concurrently as they do one at a time; the live ccting watcher and Ting index integrity belong to the Ting team's joint run.

use ccsrv_db::OpenMode;
use cjin_store::{CallKind, CallStart, History, Holder, Live, Newest, Observations, Prune, RegistrationIndex, SavedRun, Unusable};
use cjin_store_db::{open_store, Database};
use std::collections::BTreeMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Barrier;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Debug, PartialEq, Eq)]
struct Answer {
    observations: BTreeMap<String, Vec<String>>,
    latest: Newest,
    held: bool,
}

struct Sequence<'a> {
    db: Database,
    test: &'a str,
    top: &'a Path,
    folders: &'a [PathBuf; 2],
    first: String,
    latest: Option<Newest>,
    contended: bool,
}

impl<'a> Sequence<'a> {
    fn new(state: &Path, id: &str, test: &'a str, top: &'a Path, folders: &'a [PathBuf; 2], contended: bool) -> Result<Self, String> {
        let db = open_store(state, id, id, OpenMode::Write).map_err(|e| format!("{test} open_store: {e}"))?;
        Ok(Self { db, test, top, folders, first: String::new(), latest: None, contended })
    }

    fn step(&mut self, step: usize) -> Result<(), String> {
        let named = |what: &str, e: String| format!("{} {what}: {e}", self.test);
        match step {
            0 => {
                let since = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| named("clock", e.to_string()))?;
                let started = i64::try_from(since.as_millis()).map_err(|e| named("clock", e.to_string()))?;
                self.db.start_call(&CallStart { pid: std::process::id(), started_ms: started, folder: self.top.to_path_buf(), commit: None, kind: CallKind::Prove }).map_err(|e| named("start_call", e))?;
            }
            1 => {
                for key in ["k1", "k2", "k3", "k4", "k5", "k6"] {
                    std::thread::sleep(Duration::from_millis(3));
                    let run = SavedRun { test: self.test, ..super::support::run(key, "pass", &[]) };
                    let id = self.db.save_run(&run, &[]).map_err(|e| named("save_run", e))?;
                    if key == "k1" { self.first = id; }
                }
            }
            2 => {
                let mut latest = self.db.latest_keys(&[self.test.into()]).map_err(|e| named("latest_keys", e))?;
                self.latest = Some(latest.remove(self.test).ok_or_else(|| named("latest_keys", "no key".into()))?);
            }
            3 => self.db.close_call(Some(&Holder {
                folder: self.top.to_path_buf(), commit: None, results: vec![self.first.clone()], receipts: vec![], listings: vec![],
            })).map_err(|e| named("close_call", e))?,
            4 => match self.db.prune_all(&Prune {
                versions: vec![], live: Some(Live { folders: self.folders.to_vec(), commits: vec![] }),
            }) {
                Ok(_) => {}
                Err(e) if self.contended && Unusable::of(&e).is_some_and(|u| u.reason == Unusable::PRUNE_RUNNING) => {}
                Err(e) => return Err(named("prune_all", e)),
            },
            _ => unreachable!(),
        }
        Ok(())
    }
}

fn steps(seq: &mut Sequence, range: std::ops::Range<usize>, failed: &mut Option<String>) {
    for step in range {
        if failed.is_none() {
            let done = catch_unwind(AssertUnwindSafe(|| seq.step(step)));
            *failed = done.unwrap_or_else(|_| Err(format!("{} step {step} panicked", seq.test))).err();
        }
    }
}

fn git(home: &Path, repo: &Path, args: &[&str]) {
    let mut git = Command::new("git");
    procio::clear_git_overrides(&mut git);
    let output = git.arg("-C").arg(repo)
        .env("GIT_CONFIG_NOSYSTEM", "1").env("GIT_CONFIG_GLOBAL", "/dev/null").env("HOME", home)
        .args(["-c", "user.name=Jin Test", "-c", "user.email=jin@example.invalid", "-c", "commit.gpgsign=false"])
        .args(args).output().unwrap();
    assert!(output.status.success(), "git {args:?}: {output:?}");
}

#[derive(Clone, Copy)]
enum Schedule { Serial, Lockstep, OpenCall }

fn finished(seq: Result<Sequence, String>, failed: Option<String>) -> Result<(String, Newest), String> {
    let seq = seq?;
    if let Some(e) = failed { return Err(e); }
    Ok((seq.first, seq.latest.ok_or("no latest key read")?))
}

fn run_schedule(state: &Path, id: &str, folders: &[PathBuf; 2], names: [&str; 2], schedule: Schedule) -> [Result<(String, Newest), String>; 2] {
    if let Schedule::Serial = schedule {
        return [0, 1].map(|index| {
            let mut seq = Sequence::new(state, id, names[index], &folders[index], folders, false);
            let mut failed = None;
            if let Ok(seq) = &mut seq { steps(seq, 0..5, &mut failed); }
            finished(seq, failed)
        });
    }
    let barrier = Barrier::new(2);
    std::thread::scope(|scope| {
        [0, 1].map(|index| {
            let barrier = &barrier;
            scope.spawn(move || {
                let contended = matches!(schedule, Schedule::Lockstep);
                let mut seq = catch_unwind(AssertUnwindSafe(|| Sequence::new(state, id, names[index], &folders[index], folders, contended)))
                    .unwrap_or_else(|_| Err(format!("{} open_store panicked", names[index])));
                let mut failed = None;
                let mut run = |range: std::ops::Range<usize>, failed: &mut Option<String>| {
                    if let Ok(seq) = &mut seq { steps(seq, range, failed); }
                };
                match (schedule, index) {
                    (Schedule::Lockstep, _) => for step in 0..5 { barrier.wait(); run(step..step + 1, &mut failed); },
                    (_, 0) => {
                        run(0..2, &mut failed);
                        barrier.wait();
                        barrier.wait();
                        run(2..5, &mut failed);
                    }
                    _ => {
                        barrier.wait();
                        run(0..5, &mut failed);
                        barrier.wait();
                    }
                }
                finished(seq, failed)
            })
        }).map(|thread| thread.join().unwrap_or_else(|_| Err("a sequence panicked".into())))
    })
}

fn answers(state: &Path, id: &str, folders: &[PathBuf; 2], schedule: Schedule) -> Result<[Answer; 2], String> {
    drop(open_store(state, id, id, OpenMode::Write).map_err(|e| format!("open_store: {e}"))?);
    let names = ["one:t", "two:t"];
    let [one, two] = run_schedule(state, id, folders, names, schedule);
    let sequences = [one?, two?];
    let db = open_store(state, id, id, OpenMode::Write).map_err(|e| format!("open_store: {e}"))?;
    let mut out = Vec::new();
    for (name, (first, latest)) in names.into_iter().zip(sequences) {
        let observations = db.observations_of(&[name.into()])?.into_iter().map(|((_, key), values)| {
            let mut outcomes: Vec<_> = crate::support::read(&values).iter().map(|value| value.outcome.clone()).collect();
            outcomes.sort();
            (key, outcomes)
        }).collect();
        out.push(Answer { observations, latest, held: db.observation_of(&first)?.is_some() });
    }
    out.try_into().map_err(|_| "two answers expected".into())
}

#[test]
fn two_worktrees_on_one_store_answer_as_one_at_a_time() {
    let repo = tempfile::tempdir().unwrap();
    let one = repo.path().join("one");
    let two = repo.path().join("two");
    std::fs::create_dir(&one).unwrap();
    git(repo.path(), &one, &["init", "-q"]);
    std::fs::write(one.join("file"), "one\n").unwrap();
    git(repo.path(), &one, &["add", "file"]);
    git(repo.path(), &one, &["commit", "-q", "-m", "initial"]);
    git(repo.path(), &one, &["worktree", "add", "-q", "--detach", two.to_str().unwrap()]);
    let first = cjin_repo_git::open_repo(&one).unwrap();
    let second = cjin_repo_git::open_repo(&two).unwrap();
    assert_eq!(first.id, second.id);
    assert_ne!(first.top, second.top);
    let folders = [first.top, second.top];
    let expected = || Answer {
        observations: ["k1", "k5", "k6"].into_iter().map(|key| (key.into(), vec!["pass".into()])).collect(),
        latest: Newest::Usable("k6".into()), held: true,
    };
    let mut reference = None;
    let mut failures = Vec::new();
    for (name, schedule) in [("one after the other", Schedule::Serial), ("lockstep", Schedule::Lockstep), ("inside an open call", Schedule::OpenCall)] {
        let state = tempfile::tempdir().unwrap();
        let found = match answers(state.path(), first.id.as_deref().expect("the repository has a commit, so open_repo gives an id"), &folders, schedule) {
            Ok(found) => found,
            Err(e) => { failures.push(format!("{name}: {e}")); continue; }
        };
        let literal = [expected(), expected()];
        if found != literal { failures.push(format!("{name}: expected {literal:?}, found {found:?}")); }
        if let Some(reference) = &reference {
            if &found != reference { failures.push(format!("{name}: expected serial {reference:?}, found {found:?}")); }
        } else { reference = Some(found); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
