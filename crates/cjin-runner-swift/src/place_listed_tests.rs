// codechi:test zut
use super::place_listed;
use crate::Target;
use cjin_ting::{Declaration, NotReady, NotYetWhy, Passage, Reach, TestFile, Ting, TingError};
use std::cell::RefCell;
use std::collections::BTreeMap;

struct Recording {
    failure: Option<(&'static str, TingError)>,
    asked: RefCell<Vec<String>>,
}

impl Ting for Recording {
    fn test_files(&self) -> Result<Vec<TestFile>, TingError> { unreachable!() }
    fn reach(&self, _: &[String]) -> Result<Reach, TingError> { unreachable!() }
    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { unreachable!() }
    fn declared_all(&self, names: &[String], under: &str) -> Result<BTreeMap<String, Vec<Declaration>>, TingError> {
        self.asked.borrow_mut().push(under.into());
        assert_eq!(names, ["check"]);
        if let Some((folder, error)) = &self.failure {
            if under == *folder { return Err(error.clone()); }
        }
        Ok([("check".into(), vec![Declaration {
            path: format!("{under}/Test.swift"), qualified: "check".into(),
        }])].into())
    }
}

#[derive(Default)]
struct Cutting {
    batches: RefCell<Vec<Vec<String>>>,
}

impl Ting for Cutting {
    fn test_files(&self) -> Result<Vec<TestFile>, TingError> { unreachable!() }
    fn reach(&self, _: &[String]) -> Result<Reach, TingError> { unreachable!() }
    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { unreachable!() }
    fn declared_all(&self, names: &[String], under: &str) -> Result<BTreeMap<String, Vec<Declaration>>, TingError> {
        assert_eq!(under, "Tests/A");
        self.batches.borrow_mut().push(names.to_vec());
        if names.iter().any(|name| name == "cut") {
            return Err(TingError::NotReady(NotReady::CutShort("cut".into())));
        }
        Ok(names.iter().map(String::as_str).chain(["cut"]).map(|name| (name.into(), vec![Declaration {
            path: format!("{under}/{name}.swift"), qualified: name.into(),
        }])).collect())
    }
}

#[test]
fn place_listed_retries_and_leaves_only_the_cut_name_at_target_level() {
    let ting = Cutting::default();
    let targets = [Target {
        name: "A".into(), module: "A".into(), test: true, folder: "Tests/A".into(),
        files: ["alpha.swift", "cut.swift", "omega.swift", "Helper.c"].map(|f| format!("Tests/A/{f}")).into(),
        ..Target::default()
    }];
    let ours = ["A.alpha()", "A.cut()", "A.omega()"].map(|id| (id, &targets[0]));
    let (tests, holders, failed) = place_listed(Some(&ting), "r", "Tests", &targets, &ours);
    assert_eq!(failed, None);
    assert_eq!(tests, ["r:Tests/A/alpha.swift::A.alpha()", "r:Tests/A/::A.cut()", "r:Tests/A/omega.swift::A.omega()"]);
    assert_eq!(holders, BTreeMap::from([("r:Tests/A/::A.cut()".into(), vec![
        "Tests/A/alpha.swift".into(), "Tests/A/cut.swift".into(), "Tests/A/omega.swift".into(), "Tests/A/Helper.c".into(),
    ])]));
    assert_eq!(ting.batches.into_inner(), [
        vec!["alpha", "cut", "omega"], vec!["alpha"], vec!["cut", "omega"], vec!["cut"], vec!["omega"],
    ]);
}

#[test]
fn place_listed_keeps_first_ting_error_and_lists_unanswered_targets_whole() {
    let targets = ["A", "B"].map(|name| Target {
        name: name.into(), module: name.into(), test: true, folder: format!("Tests/{name}"),
        files: ["Test.swift", "Extra.swift", "Asset.swift", "Helper.c"].map(|f| format!("Tests/{name}/{f}")).into(),
        resources: vec![format!("Tests/{name}/Asset.swift")], ..Target::default()
    });
    let ours = [("A.check()", &targets[0]), ("B.check()", &targets[1])];
    let whole = ["r:Tests/A/::A.check()", "r:Tests/B/::B.check()"];
    let placed = ["r:Tests/A/Test.swift::A.check()", "r:Tests/B/Test.swift::B.check()"];
    let built_from = |name: &str| ["Test.swift", "Extra.swift", "Asset.swift", "Helper.c"].map(|f| format!("Tests/{name}/{f}")).to_vec();
    let holders = BTreeMap::from([(whole[0].to_string(), built_from("A")), (whole[1].to_string(), built_from("B"))]);
    for error in [
        TingError::NotReady(NotReady::NoIndex), TingError::NotReady(NotReady::NotYet(NotYetWhy::Building)),
        TingError::NotReady(NotReady::Stale("Test.swift".into())), TingError::NotFound,
        TingError::NotReady(NotReady::Silent(60)), TingError::NotReady(NotReady::PlainText("oops".into())),
        TingError::Other("bad reply".into()),
    ] {
        let ting = Recording { failure: Some(("Tests/A", error.clone())), asked: RefCell::default() };
        let result = place_listed(Some(&ting), "r", "Tests", &targets, &ours);
        assert_eq!(result, (whole.map(String::from).to_vec(), holders.clone(), Some(error.clone())), "{error:?}");
        assert_eq!(ting.asked.into_inner(), ["Tests/A"], "{error:?}");
    }
    let (tests, found, failed) = place_listed(None, "r", "Tests", &targets, &ours);
    assert_eq!(tests, whole);
    assert_eq!(found, holders);
    assert_eq!(failed, None);
    for (error, expected, expected_holders) in [
        (Some(TingError::NotFound), [placed[0], whole[1]], BTreeMap::from([(whole[1].to_string(), holders[whole[1]].clone())])),
        (None, placed, BTreeMap::new()),
    ] {
        let ting = Recording { failure: error.clone().map(|e| ("Tests/B", e)), asked: RefCell::default() };
        let (tests, found, failed) = place_listed(Some(&ting), "r", "Tests", &targets, &ours);
        assert_eq!(tests, expected, "{error:?}");
        assert_eq!(found, expected_holders, "{error:?}");
        assert_eq!(failed, error);
        assert_eq!(ting.asked.into_inner(), ["Tests/A", "Tests/B"]);
    }
}
