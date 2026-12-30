// codechi:test zut
use super::*;
use cjin_cases::TestKind;
use cjin_rows::{Row, WT};
use cjin_runner::BuildRecords;
use cjin_store::{BuildReads, CallKind, CallStart, History, Live, Observations, Prune, StagedRun, UnsettledListing};
use std::sync::Mutex;
use std::time::{Duration, Instant, UNIX_EPOCH};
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
        let builds = BuildRecords { reads: vec![], writes: vec![] };
        let base = Instant::now();
        let runs = cases.iter().zip([2, 2, 2, 1, 1, 1, 2]).map(|((case, ..), seconds)| {
            (case, saved(case), None, UNIX_EPOCH + Duration::from_secs(seconds), base + Duration::from_secs(seconds), &builds)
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
    ended_monotonic: Instant,
    tests: Vec<String>,
    reads: Vec<(String, String, Vec<Row>)>,
    writes: Vec<(String, Vec<String>)>,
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
            ended_monotonic: batch.ended_monotonic,
            tests: batch.runs.iter().map(|run| run.test.into()).collect(),
            reads: batch.build_reads.iter().map(|read| (read.unit.into(), read.artifact.into(), read.rows.to_vec())).collect(),
            writes: batch.build_writes.iter().map(|write| (write.unit.into(), write.files.to_vec())).collect(),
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

fn check_save_made_with(mode: WatchMode, staged_mode: bool, wall_seconds: [u64; 2]) {
    let db = started();
    let recording = RecordingSettlement { db: &db, calls: Mutex::new(Vec::new()) };
    let cases = ["late", "early"].map(|id| TestCase {
        id: id.into(), runner: "cargo".into(), kind: TestKind::Pytest { node: id.into() },
    });
    let builds = [
        BuildRecords {
            reads: vec![("late-unit".into(), "late-artifact".into(), vec![Row::new(WT, "late.rs", "late-hash")])],
            writes: vec![("late-unit".into(), vec!["late-output".into()])],
        },
        BuildRecords {
            reads: vec![("early-unit".into(), "early-artifact".into(), vec![Row::new(WT, "early.rs", "early-hash")])],
            writes: vec![("early-unit".into(), vec!["early-output".into()])],
        },
    ];
    let permit = cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
    let base = Instant::now();
    let (ids, staged_ids, linked) = save_made_with(&db, &recording, mode,
        cases.iter().zip(&builds).zip(wall_seconds).zip([2, 1]).map(|(((case, build), wall), measured)| {
            (case, saved(case), None, UNIX_EPOCH + Duration::from_secs(wall), base + Duration::from_secs(measured), build)
        }), (&crate::Latch::default(), &permit), &|_| (".".into(), None));
    let calls = recording.calls.lock().unwrap();
    if staged_mode {
        assert_eq!(calls.len(), 2, "{mode:?}");
        assert_eq!(calls[0].ended_at, UNIX_EPOCH + Duration::from_secs(wall_seconds[1]));
        assert_eq!(calls[1].ended_at, UNIX_EPOCH + Duration::from_secs(wall_seconds[0]));
        assert_eq!(calls[0].ended_monotonic, base + Duration::from_secs(1));
        assert_eq!(calls[1].ended_monotonic, base + Duration::from_secs(2));
        assert_eq!(calls[0].tests, ["early"]);
        assert_eq!(calls[1].tests, ["late"]);
        assert_eq!(calls[0].reads, builds[1].reads);
        assert_eq!(calls[0].writes, builds[1].writes);
        assert_eq!(calls[1].reads, builds[0].reads);
        assert_eq!(calls[1].writes, builds[0].writes);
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
    ($name:ident, $mode:expr, $staged:expr, $wall:expr) => {
        #[test]
        fn $name() { check_save_made_with($mode, $staged, $wall); }
    };
}

watch_case!(save_made_with_off, WatchMode::Off, false, [2, 1]);
watch_case!(save_made_with_legacy, WatchMode::Legacy, false, [2, 1]);
watch_case!(save_made_with_files, WatchMode::Files, true, [2, 1]);
watch_case!(save_made_with_directories, WatchMode::Directories, true, [2, 1]);
watch_case!(save_made_with_files_equal_wall, WatchMode::Files, true, [1, 1]);
watch_case!(save_made_with_directories_equal_wall, WatchMode::Directories, true, [1, 1]);
watch_case!(save_made_with_files_backwards_wall, WatchMode::Files, true, [1, 2]);
watch_case!(save_made_with_directories_backwards_wall, WatchMode::Directories, true, [1, 2]);

#[test]
fn sibling_build_records_are_published_in_run_order_with_repeats() {
    let db = started();
    let recording = RecordingSettlement { db: &db, calls: Mutex::new(Vec::new()) };
    let cases = ["first", "second"].map(|id| TestCase {
        id: id.into(), runner: "cargo".into(), kind: TestKind::Pytest { node: id.into() },
    });
    let read = |hash| ("unit".to_string(), "artifact".to_string(), vec![Row::new(WT, "lib.rs", hash)]);
    let write = |file: &str| ("unit".to_string(), vec![file.to_string()]);
    let builds = [
        BuildRecords { reads: vec![read("a"), read("b")], writes: vec![write("a"), write("b")] },
        BuildRecords { reads: vec![read("a")], writes: vec![write("a")] },
    ];
    let permit = cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
    let base = Instant::now();
    save_made_with(&db, &recording, WatchMode::Files,
        cases.iter().zip(&builds).map(|(case, build)| (case, saved(case), None, UNIX_EPOCH, base, build)),
        (&crate::Latch::default(), &permit), &|_| (".".into(), None));
    {
        let calls = recording.calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].reads, [read("a"), read("b"), read("a")]);
        assert_eq!(calls[0].writes, [write("a"), write("b"), write("a")]);
    }
    recording.settle_call().unwrap();
    assert_eq!(db.build_reads("unit", "artifact").unwrap(), Some(read("a").2));
    assert_eq!(db.build_writes("unit").unwrap(), Some(write("a").1));
}

#[test]
fn runs_without_results_are_published_or_withdrawn_by_their_own_id() {
    let db = started();
    let recording = RecordingSettlement { db: &db, calls: Mutex::new(Vec::new()) };
    let permit = cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
    let batch = UnsettledRun {
        runs: &[], ended_at: UNIX_EPOCH, ended_monotonic: Instant::now(), runner: "cargo", root: ".", tools: &[], files: &[],
        replaced: &[], kept: &[], build_reads: &[], build_writes: &[],
    };
    let builds = ["withdrawn", "kept"].map(|unit| BuildRecords {
        reads: vec![(unit.into(), "artifact".into(), vec![Row::new(WT, "lib.rs", unit)])],
        writes: vec![(unit.into(), vec!["output".into()])],
    });
    let [first, second] = builds.each_ref().map(|build| {
        stage_group(&recording, batch, &[build], (&crate::Latch::default(), &permit)).unwrap()
    });
    assert!(!first.id.is_empty());
    assert!(!second.id.is_empty());
    assert_ne!(first.id, second.id);
    assert!(first.result_ids.is_empty());
    assert!(second.result_ids.is_empty());
    recording.withdraw_run(&first.id).unwrap();
    recording.settle_call().unwrap();
    assert_eq!(db.build_reads("withdrawn", "artifact").unwrap(), None);
    assert_eq!(db.build_writes("withdrawn").unwrap(), None);
    assert_eq!(db.build_reads("kept", "artifact").unwrap(), Some(builds[1].reads[0].2.clone()));
    assert_eq!(db.build_writes("kept").unwrap(), Some(builds[1].writes[0].1.clone()));
}
