// codechi:test zut
use super::stored_place::stored_place;
use super::stored_placement::stored_placement;
use cjin_cases::{RunnerConfig, TestCase};
use cjin_procedure::Runners;
use cjin_runner::{Chain, Discovery, ListingError, RunError, Runner, TestRun};
use std::path::Path;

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
            let runners = One(StandIn {
                stored: stored.map(|file| file.map(String::from)).map_err(String::from),
                holder: holder.map(String::from),
            });
            let placement: Result<Option<(String, Option<String>)>, String> = placement
                .map(|found| found.map(|(path, holder)| (path.to_string(), holder.map(String::from)))).map_err(String::from);
            let place: Result<Option<(String, bool)>, String> = place
                .map(|found| found.map(|(path, product)| (path.to_string(), product))).map_err(String::from);
            assert_eq!(stored_placement(&configs, &runners, id), placement, "{label}");
            assert_eq!(stored_place(&configs, &runners, id), place, "{label}");
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
