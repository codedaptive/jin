// codechi:test zut
use super::place_listed;
use crate::{Kept, Target};
use cjin_ting::{Declaration, NotReady, NotYetWhy, Passage, Reach, TestFile, Ting, TingError};
use std::cell::RefCell;
use std::collections::BTreeMap;

struct Recording {
    failure: Option<TingError>,
    asked: RefCell<Vec<(String, Vec<String>)>>,
}

impl Ting for Recording {
    fn test_files(&self) -> Result<Vec<TestFile>, TingError> { unreachable!() }
    fn reach(&self, _: &[String]) -> Result<Reach, TingError> { unreachable!() }
    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { unreachable!() }
    fn declared_all(&self, names: &[String], under: &str) -> Result<BTreeMap<String, Vec<Declaration>>, TingError> {
        self.asked.borrow_mut().push((under.into(), names.to_vec()));
        if let Some(error) = &self.failure {
            return Err(error.clone());
        }
        Ok([
            ("verify".into(), vec![
                Declaration { path: "Pkg/Tests/A/Test.swift".into(), qualified: "verify".into() },
                Declaration { path: "Pkg/Tests/B/Extra.swift".into(), qualified: "verify".into() },
            ]),
            ("check".into(), vec![Declaration { path: "Pkg/Tests/B/Test.swift".into(), qualified: "check".into() }]),
        ].into())
    }
}

#[test]
fn place_listed_asks_once_per_package_and_places_within_each_target() {
    let files = |name: &str| ["Test.swift", "Extra.swift", "Asset.swift", "Helper.c"].map(|f| format!("Pkg/Tests/{name}/{f}")).to_vec();
    let [a, b] = ["A", "B"].map(|name| Target {
        name: name.into(), module: name.into(), test: true, folder: format!("Pkg/Tests/{name}"),
        files: files(name), resources: vec![format!("Pkg/Tests/{name}/Asset.swift")], ..Target::default()
    });
    let ours = [("A.verify()", &a), ("B.check()", &b), ("B.Suite/verify()", &b)];
    let whole = ["r:Pkg/Tests/A/::A.verify()", "r:Pkg/Tests/B/::B.check()", "r:Pkg/Tests/B/::B.Suite/verify()"];
    let holders = BTreeMap::from([
        (whole[0].to_string(), Kept { holders: files("A"), file: None }),
        (whole[1].to_string(), Kept { holders: files("B"), file: None }),
        (whole[2].to_string(), Kept { holders: files("B"), file: None }),
    ]);
    let batch = [(String::from("Pkg"), vec![String::from("check"), String::from("verify")])];
    for failure in [
        None, Some(TingError::NotReady(NotReady::NoIndex)), Some(TingError::NotReady(NotReady::NotYet(NotYetWhy::Building))),
        Some(TingError::NotReady(NotReady::Stale("Test.swift".into()))), Some(TingError::NotFound),
        Some(TingError::NotReady(NotReady::Silent(60))), Some(TingError::NotReady(NotReady::PlainText("oops".into()))),
        Some(TingError::Other("bad reply".into())),
    ] {
        let ting = Recording { failure: failure.clone(), asked: RefCell::default() };
        let (tests, found, failed) = place_listed(Some(&ting), "r", "Pkg/Tests", "Pkg", &ours);
        assert_eq!(ting.asked.into_inner(), batch, "{failure:?}");
        assert_eq!(failed, failure);
        if failure.is_some() {
            assert_eq!(tests, whole, "{failure:?}");
            assert_eq!(found, holders, "{failure:?}");
        } else {
            assert_eq!(tests, ["r:Pkg/Tests/A/Test.swift::A.verify()", "r:Pkg/Tests/B/Test.swift::B.check()", whole[2]]);
            assert_eq!(found, BTreeMap::from([(whole[2].to_string(), Kept {
                holders: files("B"), file: Some("Pkg/Tests/B/Extra.swift".into()),
            })]));
        }
    }
    let (tests, found, failed) = place_listed(None, "r", "Pkg/Tests", "Pkg", &ours);
    assert_eq!(tests, whole);
    assert_eq!(found, holders);
    assert_eq!(failed, None);
    let ting = Recording { failure: None, asked: RefCell::default() };
    let (tests, _, _) = place_listed(Some(&ting), "r", "Pkg/Tests", "", &[("A.()", &a)]);
    assert_eq!(tests, ["r:Pkg/Tests/A/::A.()"]);
    assert!(ting.asked.into_inner().is_empty());
}
