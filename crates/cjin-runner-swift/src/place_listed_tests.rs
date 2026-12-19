// codechi:test zut
use super::place_listed;
use crate::Target;
use cjin_ting::{Declaration, NotReady, Passage, Reach, TestFile, Ting, TingError};
use std::cell::RefCell;
use std::collections::BTreeMap;
use ting_fake::Unready;

struct Recording {
    unready: Option<Unready>,
    asked: RefCell<Vec<String>>,
}

impl Ting for Recording {
    fn test_files(&self) -> Result<Vec<TestFile>, TingError> { unreachable!() }
    fn reach(&self, _: &[String]) -> Result<Reach, TingError> { unreachable!() }
    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { unreachable!() }
    fn declared_all(&self, names: &[String], under: &str) -> Result<BTreeMap<String, Vec<Declaration>>, TingError> {
        self.asked.borrow_mut().push(under.into());
        if let Some(ting) = &self.unready {
            return ting.declared_all(names, under);
        }
        assert_eq!(names, ["check"]);
        Ok([("check".into(), vec![Declaration {
            path: format!("{under}/Test.swift"), qualified: "check".into(),
        }])].into())
    }
}

#[test]
fn place_listed_stops_on_ting_error_and_lists_unanswered_targets_whole() {
    let targets = ["A", "B"].map(|name| Target {
        name: name.into(), module: name.into(), test: true, folder: format!("Tests/{name}"),
        files: vec![format!("Tests/{name}/Test.swift")], ..Target::default()
    });
    let ours = [("A.check()", &targets[0]), ("B.check()", &targets[1])];
    for (row, unready, expected, asked, error) in [
        ("not_ready", Some(Unready { reason: NotReady::NoIndex }),
            ["r:Tests/A/::A.check()", "r:Tests/B/::B.check()"],
            vec!["Tests/A"], Some(TingError::NotReady(NotReady::NoIndex))),
        ("answered", None, ["r:Tests/A/Test.swift::A.check()", "r:Tests/B/Test.swift::B.check()"],
            vec!["Tests/A", "Tests/B"], None),
    ] {
        let ting = Recording { unready, asked: RefCell::default() };
        let (tests, holders, failed) = place_listed(&ting, "r", "Tests", &targets, &ours);
        assert_eq!(tests, expected, "{row}");
        assert_eq!(failed, error, "{row}");
        assert_eq!(ting.asked.into_inner(), asked, "{row}");
        if error.is_some() {
            assert_eq!(holders[expected[0]], ["Tests/A/Test.swift"], "{row}");
            assert_eq!(holders[expected[1]], ["Tests/B/Test.swift"], "{row}");
        } else {
            assert!(holders.is_empty(), "{row}");
        }
    }
}
