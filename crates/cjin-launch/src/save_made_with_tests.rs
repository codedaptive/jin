// codechi:test zut
use super::*;
use cjin_cases::TestKind;
use cjin_store::{History, Live, Observations, Prune, UnsettledListing};
use std::sync::Mutex;
use std::time::{Duration, UNIX_EPOCH};
use store_memory::Memory;

fn saved(case: &TestCase) -> SavedRun<'_> {
    SavedRun {
        test: &case.id, key: "key", rows: &[], duration_ms: Some(1), platform: "host",
        outcome: "pass", reason: None, output: "", caller: "cjin", group: None,
    }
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
        let ids = save_made_with(&db, &db, WatchMode::Off, runs, (&crate::Latch::default(), &permit), &|case| {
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

#[derive(Default)]
struct Staged(Mutex<Vec<(SystemTime, String, usize)>>);

impl RunSettlement for Staged {
    fn save_runs_unsettled(&self, batch: UnsettledRun<'_>) -> Result<Vec<String>, String> {
        self.0.lock().unwrap().push((batch.ended_at, batch.runner.into(), batch.runs.len()));
        Ok(batch.runs.iter().map(|run| run.test.into()).collect())
    }

    fn withdraw_run(&self, _: &[String]) -> Result<(), String> { unreachable!() }
    fn settle_call(&self) -> Result<(), String> { unreachable!() }
    fn save_listing_unsettled(&self, _: UnsettledListing<'_>) -> Result<String, String> { unreachable!() }
    fn withdraw_listing(&self, _: &str) -> Result<(), String> { unreachable!() }
}

#[test]
fn staging_orders_by_end_then_first_runner_at_the_same_root() {
    let early = UNIX_EPOCH;
    let late = early + Duration::from_micros(1);
    let cases = [
        ("a", "cargo", late), ("b", "swift", early), ("c", "cargo", early), ("d", "swift", early),
    ].map(|(id, runner, end)| {
        let kind = TestKind::Pytest { node: id.into() };
        (TestCase { id: id.into(), runner: runner.into(), kind }, end)
    });
    let staged = Staged::default();
    let permit = cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
    save_made_with(&Memory::default(), &staged, WatchMode::Files,
        cases.iter().map(|(case, end)| (case, saved(case), None, *end)),
        (&crate::Latch::default(), &permit), &|_| (".".into(), None));
    assert_eq!(staged.0.into_inner().unwrap(), [
        (early, "swift".into(), 2), (early, "cargo".into(), 1), (late, "cargo".into(), 1),
    ]);
}
