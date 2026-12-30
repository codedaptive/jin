// codechi:test zut
use super::*;
use cjin_cases::TestKind;
use cjin_store::{CallKind, CallStart, History, Live, Observations, Prune, StagedRun, UnsettledListing};
use std::sync::Mutex;
use std::time::{Duration, UNIX_EPOCH};
use store_memory::Memory;

fn saved(case: &TestCase) -> SavedRun<'_> {
    SavedRun {
        test: &case.id, key: "key", rows: &[], duration_ms: Some(1), platform: "host",
        outcome: "pass", reason: None, output: "", caller: "cjin", group: None,
    }
}

fn started() -> Memory {
    let db = Memory::default();
    db.start_call(&CallStart {
        pid: 123, started_ms: 1000, folder: "/repo".into(), commit: None, kind: CallKind::Prove,
    }).unwrap();
    db
}

#[test]
fn save_made_with_preserves_order_and_scopes_versions_to_runner_and_root() {
    let cases = [
        ("a1", "cargo", "crates/a", Some("1")),
        ("b1", "cargo", "crates/b", Some("1")),
        ("other", "py", "crates/a", Some("3")),
        ("a2", "cargo", "crates/a", Some("2")),
        ("b2", "cargo", "crates/b", Some("1")),
        ("c1", "cargo", "crates/c", Some("1")),
        ("c2", "cargo", "crates/c", None),
    ].map(|(id, runner, root, version)| {
        let kind = TestKind::Pytest { node: id.into() };
        (TestCase { id: id.into(), runner: runner.into(), kind }, root, version)
    });
    for (runner, root, version, present) in [
        ("cargo", "crates/a", "2", [true; 7]),
        ("cargo", "crates/a", "3", [true; 7]),
        ("cargo", "crates/b", "2", [true, false, true, true, false, true, true]),
        ("cargo", "crates/b", "1", [true; 7]),
        ("py", "crates/a", "4", [true, true, false, true, true, true, true]),
        ("cargo", "crates/c", "2", [true; 7]),
    ] {
        let db = Memory::default();
        let runs = cases.iter().zip([2, 2, 2, 1, 1, 1, 2]).map(|((case, ..), seconds)| {
            (case, saved(case), None, UNIX_EPOCH + Duration::from_secs(seconds))
        });
        let permit = cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
        let (ids, ..) = save_made_with(&db, &db, WatchMode::Off, runs, (&crate::Latch::default(), &permit), &|case| {
            let (_, root, version) = cases.iter().find(|(c, ..)| c.id == case.id).unwrap();
            ((*root).into(), version.map(|version| vec![("compiler".into(), version.into())]))
        });
        let tests: Vec<_> = ids.iter().map(|id| db.observation_of(id).unwrap().unwrap().test).collect();
        assert_eq!(tests, ["a1", "b1", "other", "a2", "b2", "c1", "c2"]);
        db.prune_all(&Prune {
            live: Some(Live { folders: vec![], commits: vec![] }),
            versions: vec![((runner.into(), root.into()), vec![("compiler".into(), version.into())])],
        }).unwrap();
        let kept: Vec<_> = ids.iter().map(|id| db.observation_of(id).unwrap().is_some()).collect();
        assert_eq!(kept, present, "{runner} {root} {version}");
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Captured {
    ended_at: SystemTime,
    tests: Vec<String>,
    staged: StagedRun,
}

struct RecordingSettlement<'a> {
    db: &'a Memory,
    calls: Mutex<Vec<Captured>>,
}

impl RunSettlement for RecordingSettlement<'_> {
    fn save_runs_unsettled(&self, batch: UnsettledRun<'_>) -> Result<StagedRun, String> {
        let staged = self.db.save_runs_unsettled(batch)?;
        self.calls.lock().unwrap().push(Captured {
            ended_at: batch.ended_at,
            tests: batch.runs.iter().map(|run| run.test.into()).collect(),
            staged: staged.clone(),
        });
        Ok(staged)
    }

    fn withdraw_run(&self, id: &str) -> Result<(), String> { self.db.withdraw_run(id) }
    fn settle_call(&self) -> Result<(), String> { self.db.settle_call() }
    fn save_listing_unsettled(&self, listing: UnsettledListing<'_>) -> Result<String, String> {
        self.db.save_listing_unsettled(listing)
    }
    fn withdraw_listing(&self, id: &str) -> Result<(), String> { self.db.withdraw_listing(id) }
}

fn check_save_made_with(mode: WatchMode, staged_mode: bool) {
    let db = started();
    let recording = RecordingSettlement { db: &db, calls: Mutex::new(Vec::new()) };
    let cases = ["late", "early"].map(|id| TestCase {
        id: id.into(), runner: "cargo".into(), kind: TestKind::Pytest { node: id.into() },
    });
    let permit = cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
    let (ids, staged_ids, linked) = save_made_with(&db, &recording, mode,
        cases.iter().zip([2, 1]).map(|(case, second)| {
            (case, saved(case), None, UNIX_EPOCH + Duration::from_secs(second))
        }), (&crate::Latch::default(), &permit), &|_| (".".into(), None));
    let calls = recording.calls.lock().unwrap();
    if staged_mode {
        assert_eq!(calls.len(), 2, "{mode:?}");
        assert_eq!(calls[0].ended_at, UNIX_EPOCH + Duration::from_secs(1));
        assert_eq!(calls[1].ended_at, UNIX_EPOCH + Duration::from_secs(2));
        assert_eq!(calls[0].tests, ["early"]);
        assert_eq!(calls[1].tests, ["late"]);
        assert_eq!(ids, [calls[1].staged.result_ids[0].clone(), calls[0].staged.result_ids[0].clone()]);
        assert_ne!(calls[0].staged.id, calls[1].staged.id);
        assert_eq!(linked, [calls[0].staged.clone(), calls[1].staged.clone()]);
        assert_eq!(staged_ids, [Some(calls[1].staged.id.clone()), Some(calls[0].staged.id.clone())]);
        assert!(db.observations_of(&["late".into(), "early".into()]).unwrap().is_empty());
        drop(calls);
        recording.settle_call().unwrap();
    } else {
        assert!(calls.is_empty(), "{mode:?}");
        assert!(linked.is_empty(), "{mode:?}");
        assert_eq!(staged_ids, [None, None], "{mode:?}");
    }
    let tests: Vec<_> = ids.iter().map(|id| db.observation_of(id).unwrap().unwrap().test).collect();
    assert_eq!(tests, ["late", "early"], "{mode:?}");
}

macro_rules! watch_case {
    ($name:ident, $mode:expr, $staged:expr) => {
        #[test]
        fn $name() { check_save_made_with($mode, $staged); }
    };
}

watch_case!(save_made_with_off, WatchMode::Off, false);
watch_case!(save_made_with_legacy, WatchMode::Legacy, false);
watch_case!(save_made_with_files, WatchMode::Files, true);
watch_case!(save_made_with_directories, WatchMode::Directories, true);
