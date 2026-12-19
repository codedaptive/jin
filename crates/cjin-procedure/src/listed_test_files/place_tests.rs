use super::ListedTestFiles;
use crate::Known;
use cjin_cases::{RunnerConfig, TestCase, TestKind};
use cjin_runner::{Discovery, ListingError, RunError, Runner, TestRun};
use std::collections::BTreeSet;

struct Placement;

impl Runner for Placement {
    fn may_hold(&self, _: &TestCase, file: &str) -> Option<bool> {
        match file {
            "shop/Cart.swift" => Some(true),
            "shop/Excluded.swift" => Some(false),
            _ => None,
        }
    }

    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> { unreachable!() }
    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { unreachable!() }
}

#[test]
fn only_an_exact_placement_makes_a_member() {
    let files = ["shop/Cart.swift", "shop/Helper.swift", "shop/Excluded.swift", "shopping/Other.swift"].map(String::from);
    for (file, known, candidates, members) in [
        ("shop/", Known::NoTest, vec!["shop/Cart.swift", "shop/Helper.swift"], vec![]),
        ("shop/Cart.swift", Known::Test, vec!["shop/Cart.swift"], vec!["shop/Cart.swift"]),
    ] {
        let node = format!("{file}::Shop.Cart/testTotal");
        let case = TestCase { id: format!("sw:{node}"), runner: "sw".into(), kind: TestKind::Swift { node } };
        let mut listed = ListedTestFiles::default();
        assert_eq!(listed.place(&Placement, &case, file, files.iter()), known, "{file}");
        assert_eq!(listed.candidates, candidates.into_iter().map(String::from).collect::<BTreeSet<_>>(), "{file}");
        assert_eq!(listed.members, members.into_iter().map(String::from).collect::<BTreeSet<_>>(), "{file}");
    }
}
