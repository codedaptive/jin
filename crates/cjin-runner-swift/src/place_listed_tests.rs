// codechi:test zut
use super::place_listed;
use crate::{Kept, Target};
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
    let holders = BTreeMap::from([
        (whole[0].to_string(), Kept { holders: built_from("A"), file: None }),
        (whole[1].to_string(), Kept { holders: built_from("B"), file: None }),
    ]);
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
    let suite = "r:Tests/A/::A.Suite/check()";
    for (cases, error, expected, expected_holders) in [
        (ours, Some(TingError::NotFound), [placed[0], whole[1]], BTreeMap::from([(whole[1].to_string(), holders[whole[1]].clone())])),
        (ours, None, placed, BTreeMap::new()),
        ([("A.Suite/check()", &targets[0]), ours[1]], None, [suite, placed[1]], BTreeMap::from([
            (suite.to_string(), Kept { holders: built_from("A"), file: Some("Tests/A/Test.swift".into()) }),
        ])),
    ] {
        let ting = Recording { failure: error.clone().map(|e| ("Tests/B", e)), asked: RefCell::default() };
        let (tests, found, failed) = place_listed(Some(&ting), "r", "Tests", &targets, &cases);
        assert_eq!(tests, expected, "{error:?}");
        assert_eq!(found, expected_holders, "{error:?}");
        assert_eq!(failed, error);
        assert_eq!(ting.asked.into_inner(), ["Tests/A", "Tests/B"]);
    }
}
