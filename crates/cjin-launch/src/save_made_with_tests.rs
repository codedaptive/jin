// codechi:test zut
use super::*;
use cjin_cases::TestKind;
use cjin_store::{History, Live, Observations, Prune};
use store_memory::Memory;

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
        let runs = cases.iter().map(|(case, ..)| (case, SavedRun {
            test: &case.id, key: "key", rows: &[], duration_ms: Some(1), platform: "host",
            outcome: "pass", reason: None, output: "", caller: "cjin", group: None,
        }, None));
        let ids = save_made_with(&db, runs, (&crate::Latch::default(),&cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed)),&|case| {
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
