// codechi:test zut
use super::place_listed;
use crate::Target;
use cjin_ting::{Declaration, NotReady, NotYetWhy, Passage, Reach, TestFile, Ting, TingError};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

struct BareName(Vec<&'static str>, Option<NotReady>);

impl Ting for BareName {
    fn test_files(&self, _: &std::collections::BTreeSet<String>) -> Result<Vec<TestFile>, TingError> { unreachable!() }
    fn reach(&self, _: &[String]) -> Result<Reach, TingError> { unreachable!() }
    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { unreachable!() }
    fn declared_all(&self, names: &[String], under: &str, _: Instant)
        -> Result<BTreeMap<String, Result<Vec<Declaration>, NotReady>>, TingError> {
        assert_eq!(names, ["explicitFirst"]);
        assert_eq!(under, "Tests/V");
        Ok([("explicitFirst".into(), match &self.1 {
            Some(reason) => Err(reason.clone()),
            None => Ok(self.0.iter().map(|&path| Declaration { path: path.into(), qualified: "explicitFirst".into() }).collect()),
        })].into())
    }
}

#[test]
fn place_listed_keeps_a_unique_source_for_a_bare_declaration() {
    let level = "Tests/V/Level.swift";
    let passage = "Tests/V/Passage.swift";
    let target = Target {
        name: "V".into(), module: "V".into(), test: true, folder: "Tests/V".into(),
        files: vec![level.into(), "Tests/V/Other.swift".into(), passage.into()], ..Target::default()
    };
    let ours = [("V.PassageTests/explicitFirst()", &target)];
    let id = "r:Tests/V/::V.PassageTests/explicitFirst()";
    let stale = NotReady::Stale("Tests/V/Passage.swift".into());
    for (paths, reason, expected, expected_failed) in [
        (vec![passage], None, vec![passage.to_string()], None),
        (vec![level, passage], None, target.files.clone(), None),
        (vec![], None, target.files.clone(), None),
        (vec![passage], Some(NotReady::CutShort("limit".into())), target.files.clone(), None),
        (vec![passage], Some(stale.clone()), target.files.clone(), Some(TingError::NotReady(stale.clone()))),
    ] {
        let (tests, holders, failed) =
            place_listed(Some(&BareName(paths, reason)), "r", "Tests", std::slice::from_ref(&target), &ours, &Mutex::default(), &|_| false);
        assert_eq!(tests, [id]);
        assert_eq!(holders, BTreeMap::from([(id.to_string(), expected)]));
        assert_eq!(failed, expected_failed);
    }
}

#[test]
fn two_sources_give_target_folder_role() {
    let level = "Tests/V/Level.swift";
    let passage = "Tests/V/Passage.swift";
    let target = Target {
        name: "V".into(), module: "V".into(), test: true, folder: "Tests/V".into(),
        files: vec![level.into(), passage.into()], ..Target::default()
    };
    let (tests, holders, _) = place_listed(
        Some(&BareName(vec![level, passage], None)), "r", "Tests", std::slice::from_ref(&target),
        &[("V.explicitFirst()", &target)], &Mutex::default(), &|_| false,
    );
    assert_eq!(tests, ["r:Tests/V/::V.explicitFirst()"]);
    let runner = cjin_cases::RunnerConfig { name: "r".into(), kind: "swift".into(), roots: vec![], program: None };
    let roles = cjin_runner::test_file_roles(&runner, &tests, &holders);
    assert_eq!(roles, cjin_cases::FileRoles(BTreeMap::from([("Tests/V/".into(), cjin_cases::FileRole::TestFile)])));
    for source in [level, passage] {
        assert!(roles.0.keys().any(|folder| source.starts_with(folder.as_str())), "{source}");
    }
}

struct ByName(RefCell<Vec<(Vec<String>, String)>>);

impl Ting for ByName {
    fn test_files(&self, _: &std::collections::BTreeSet<String>) -> Result<Vec<TestFile>, TingError> { unreachable!() }
    fn reach(&self, _: &[String]) -> Result<Reach, TingError> { unreachable!() }
    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { unreachable!() }
    fn declared_all(&self, names: &[String], under: &str, _: Instant)
        -> Result<BTreeMap<String, Result<Vec<Declaration>, NotReady>>, TingError> {
        self.0.borrow_mut().push((names.to_vec(), under.into()));
        Ok(names.iter().map(|name| (name.clone(), Ok(vec![Declaration {
            path: format!("{under}/Test.swift"), qualified: name.clone(),
        }]))).collect())
    }
}

#[test]
fn place_listed_asks_for_different_names_in_the_same_folder() {
    let a = Target {
        name: "A".into(), module: "A".into(), test: true, folder: "Tests/A".into(),
        files: ["Test.swift", "Extra.swift", "Asset.swift", "Helper.c"].map(|f| format!("Tests/A/{f}")).into(),
        resources: vec!["Tests/A/Asset.swift".into()], ..Target::default()
    };
    let ting = ByName(RefCell::default());
    let memo = Mutex::default();
    for (id, expected) in [
        ("A.check()", "r:Tests/A/Test.swift::A.check()"),
        ("A.other()", "r:Tests/A/Test.swift::A.other()"),
    ] {
        let (tests, _, _) = place_listed(Some(&ting), "r", "Tests", std::slice::from_ref(&a), &[(id, &a)], &memo, &|_| false);
        assert_eq!(tests, [expected]);
    }
    assert_eq!(ting.0.into_inner(), [
        (vec!["check".into()], "Tests/A".into()),
        (vec!["other".into()], "Tests/A".into()),
    ]);
}

struct Recording {
    failure: Option<(&'static str, TingError)>,
    asked: RefCell<Vec<(String, Instant)>>,
}

impl Ting for Recording {
    fn test_files(&self, _: &std::collections::BTreeSet<String>) -> Result<Vec<TestFile>, TingError> { unreachable!() }
    fn reach(&self, _: &[String]) -> Result<Reach, TingError> { unreachable!() }
    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { unreachable!() }
    fn declared_all(&self, names: &[String], under: &str, end: Instant)
        -> Result<BTreeMap<String, Result<Vec<Declaration>, NotReady>>, TingError> {
        self.asked.borrow_mut().push((under.into(), end));
        assert_eq!(names, ["check"]);
        if let Some((folder, error)) = &self.failure {
            if under == *folder { return Err(error.clone()); }
        }
        Ok([("check".into(), Ok(vec![Declaration {
            path: format!("{under}/Test.swift"), qualified: "check".into(),
        }]))].into())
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
    let holders = BTreeMap::from([(whole[0].to_string(), built_from("A")), (whole[1].to_string(), built_from("B"))]);
    let record = |ting: Recording, folders: &[&str], left_out: &dyn Fn(&str) -> bool| {
        let result = place_listed(Some(&ting), "r", "Tests", &targets, &ours, &Mutex::default(), left_out);
        let after = Instant::now();
        let expected = cjin_runner::ting_wait_end(None);
        assert!(expected <= after + Duration::from_secs(300));
        let asked = ting.asked.into_inner();
        assert_eq!(asked.iter().map(|(folder, _)| folder.as_str()).collect::<Vec<_>>(), folders);
        for (folder, end) in asked {
            assert_eq!(end, expected, "{folder}");
        }
        result
    };
    for error in [
        TingError::NotReady(NotReady::NoIndex), TingError::NotReady(NotReady::NotYet(NotYetWhy::Building)),
        TingError::NotReady(NotReady::Stale("Test.swift".into())), TingError::NotFound,
        TingError::NotReady(NotReady::Silent(60)), TingError::NotReady(NotReady::PlainText("oops".into())),
        TingError::Other("bad reply".into()), TingError::NothingIndexedUnder("Tests/A".into()),
    ] {
        let ting = Recording { failure: Some(("Tests/A", error.clone())), asked: RefCell::default() };
        let result = record(ting, &["Tests/A"], &|_| false);
        assert_eq!(result, (whole.map(String::from).to_vec(), holders.clone(), Some(error.clone())), "{error:?}");
    }
    for (name, error, left_out) in [
        ("cut_short_first", TingError::NotReady(NotReady::CutShort("check".into())), None),
        ("nothing_under_left_out_folder", TingError::NothingIndexedUnder("Tests/A".into()), Some("Tests/A")),
    ] {
        let ting = Recording { failure: Some(("Tests/A", error)), asked: RefCell::default() };
        let result = record(ting, &["Tests/A", "Tests/B"], &|folder| Some(folder) == left_out);
        assert_eq!(result, (
            vec![whole[0].into(), placed[1].into()],
            BTreeMap::from([(whole[0].into(), built_from("A"))]),
            None,
        ), "{name}");
    }
    let (tests, found, failed) = place_listed(None, "r", "Tests", &targets, &ours, &Mutex::default(), &|_| false);
    assert_eq!(tests, whole);
    assert_eq!(found, holders);
    assert_eq!(failed, None);
    for (error, expected, expected_holders) in [
        (Some(TingError::NotFound), [placed[0], whole[1]], BTreeMap::from([(whole[1].to_string(), holders[whole[1]].clone())])),
        (None, placed, BTreeMap::new()),
    ] {
        let ting = Recording { failure: error.clone().map(|e| ("Tests/B", e)), asked: RefCell::default() };
        let (tests, found, failed) = record(ting, &["Tests/A", "Tests/B"], &|_| false);
        assert_eq!(tests, expected, "{error:?}");
        assert_eq!(found, expected_holders, "{error:?}");
        assert_eq!(failed, error);
    }
    for (failure, asked) in [
        (None, vec!["Tests/A", "Tests/B"]),
        (Some(("Tests/B", TingError::NotFound)), vec!["Tests/A", "Tests/B", "Tests/B"]),
    ] {
        let memo = Mutex::default();
        let mut ting = Recording { failure, asked: RefCell::default() };
        let (tests, _, failed) = place_listed(Some(&ting), "r", "Tests", &targets, &ours, &memo, &|_| false);
        if ting.failure.take().is_some() {
            assert_eq!(failed, Some(TingError::NotFound));
            assert_eq!(tests, [placed[0], whole[1]]);
        } else {
            assert_eq!(failed, None);
            assert_eq!(tests, placed);
        }
        let (tests, found, failed) = place_listed(Some(&ting), "r", "Tests/B", &targets, &ours, &memo, &|_| false);
        assert_eq!(tests, [placed[1]]);
        assert!(found.is_empty());
        assert_eq!(failed, None);
        assert_eq!(ting.asked.into_inner().into_iter().map(|(folder, _)| folder).collect::<Vec<_>>(), asked);
    }
}
