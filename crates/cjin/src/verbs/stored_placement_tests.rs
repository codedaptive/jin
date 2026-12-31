// codechi:test zut
use super::stored_place::stored_place;
use super::stored_placement::stored_placement;
use cjin_cases::{RunnerConfig, TestCase};
use cjin_procedure::Runners;
use cjin_runner::{Chain, Discovery, ListingError, RunError, Runner, TestRun};
use cjin_store::History;
use std::path::Path;
use store_memory::Memory;

struct StandIn {
    stored: Result<Option<String>, String>,
    holder: Option<String>,
}

impl Runner for StandIn {
    fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> { unreachable!() }
    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> { unreachable!() }
    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { self.stored.clone() }
    fn chain(&self, _: &TestCase) -> Chain { unreachable!() }
    fn holder_of(&self, _: &TestCase) -> Option<String> { self.holder.clone() }
}

struct One(StandIn);

impl Runners for One {
    fn runner(&self, _: &str) -> &dyn Runner { &self.0 }
}

#[test]
fn stored_placement_names_a_file_or_a_folder_with_its_holder() {
    let mut failed = Vec::new();
    for (label, id, stored, holder, placement, place) in [
        ("exact file", "sw:Tests/AppTests/A.swift::AppTests.A/test()", Ok(Some("Tests/AppTests/A.swift")), None,
            Ok(Some(("Tests/AppTests/A.swift", None))), Ok(Some(("Tests/AppTests/A.swift", false)))),
        ("folder with holder", "sw:Tests/AppTests/::AppTests.T/test()", Ok(Some("Tests/AppTests/")), Some("Tests/AppTests/T.swift"),
            Ok(Some(("Tests/AppTests/", Some("Tests/AppTests/T.swift")))), Ok(None)),
        ("folder without holder", "sw:Tests/AppTests/::AppTests.T/test()", Ok(Some("Tests/AppTests/")), None,
            Ok(Some(("Tests/AppTests/", None))), Ok(None)),
        ("not the runner's id", "other:x::y", Ok(None), None, Ok(None), Ok(None)),
        ("stored file error", "sw:Tests/AppTests/A.swift::AppTests.A/test()", Err("boom"), None, Err("boom"), Err("boom")),
    ] {
        let row = std::panic::catch_unwind(|| {
            let configs = [RunnerConfig { name: "sw".into(), kind: "swift".into(), roots: vec!["Tests".into()], program: None }];
            let db = Memory::default();
            db.save_feedback("listing", &["old".into()], "sw:Tests\tcode\t\t{\"Tests/AppTests/A.swift\":\"TestFile\"}\tfree").unwrap();
            let runners = One(StandIn {
                stored: stored.map(|file| file.map(String::from)).map_err(String::from),
                holder: holder.map(String::from),
            });
            let placement: Result<Option<(String, Option<String>)>, String> = placement
                .map(|found| found.map(|(path, holder)| (path.to_string(), holder.map(String::from)))).map_err(String::from);
            let place: Result<Option<(String, bool)>, String> = place
                .map(|found| found.map(|(path, product)| (path.to_string(), product))).map_err(String::from);
            assert_eq!(stored_placement(&db, &configs, &runners, id), placement, "{label}");
            assert_eq!(stored_place(&db, &configs, &runners, id), place, "{label}");
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

pub(super) fn placed_pytest() -> ([RunnerConfig; 1], impl Runners) {
    let configs = [RunnerConfig {
        name: "py".into(), kind: "pytest".into(), roots: vec!["a".into(), "b".into()], program: None,
    }];
    (configs, One(StandIn { stored: Ok(Some("a/test_a.py".into())), holder: None }))
}

#[test]
fn stored_place_uses_only_the_newest_root_roles() {
    let mut failed = Vec::new();
    for (label, old, newest, expected) in [
        ("test file", false, Some("py:a\tcode\t\t{\"a/test_a.py\":\"TestFile\"}\tfree"), Some(false)),
        ("product file", false, Some("py:a\tcode\t\t{\"a/test_a.py\":\"ProductWithTests\"}\tfree"), Some(true)),
        ("no roles", false, None, None),
        ("newest has no roles", true, Some("py:a\tcode\t"), None),
        ("newest omits this file", true, Some("py:a\tcode\t\t{\"a/other.py\":\"TestFile\"}\tfree"), None),
        ("newest failed with roles", true, Some("py:a\tcode\tfailed\t{\"a/test_a.py\":\"TestFile\"}\tfree"), None),
        ("newest failed without roles", true, Some("py:a\tcode\tfailed"), None),
        ("different root", true, Some("py:b\tcode\t\t{\"a/test_a.py\":\"ProductWithTests\"}\tfree"), Some(false)),
    ] {
        let row = std::panic::catch_unwind(|| {
            let db = Memory::default();
            if old {
                db.save_feedback("listing", &["old".into()], "py:a\tcode\t\t{\"a/test_a.py\":\"TestFile\"}\tfree").unwrap();
            }
            if let Some(note) = newest {
                db.save_feedback("listing", &["new".into()], note).unwrap();
            }
            let (configs, runners) = placed_pytest();
            assert_eq!(
                stored_place(&db, &configs, &runners, "py:a/test_a.py::test_a"),
                Ok(expected.map(|product| ("a/test_a.py".to_owned(), product))),
                "{label}",
            );
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
