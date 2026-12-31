// codechi:test zut
use cjin_ting::{NotReady, Passage, Reach, TestFile, Ting, TingError};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, OnceLock};

struct Answers {
    error: Option<(&'static str, TingError)>,
    y: Option<NotReady>,
    asked: Mutex<Vec<String>>,
}

impl Ting for Answers {
    fn test_files(&self, _: &BTreeSet<String>) -> Result<Vec<TestFile>, TingError> { unreachable!() }
    fn reach(&self, _: &[String]) -> Result<Reach, TingError> { unreachable!() }
    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { unreachable!() }
    fn mentioned_all(&self, _: &[String], under: &str, _: std::time::Instant) -> Result<BTreeMap<String, Result<Vec<String>, NotReady>>, TingError> {
        self.asked.lock().unwrap().push(under.into());
        if let Some((folder, error)) = &self.error {
            if under == *folder { return Err(error.clone()); }
        }
        let mut answer = BTreeMap::from([("x".to_string(), Ok(vec![format!("{under}/x.rs")]))]);
        if let Some(reason) = &self.y {
            answer.insert("y".into(), Err(reason.clone()));
        }
        Ok(answer)
    }
}

#[test]
fn ask_ting_answers_by_error_kind() {
    let cut = TingError::NotReady(NotReady::CutShort("x, y".into()));
    let below = TingError::NothingIndexedUnder("b/src".into());
    let root = TingError::NothingIndexedUnder("root".into());
    let present: fn(&str) -> bool = |_| false;
    let sparse: fn(&str) -> bool = |folder| folder == "b/src";
    let stale = NotReady::Stale("b/src/y.rs".into());
    let both_x = || BTreeMap::from([("x".into(), vec!["root/x.rs".into(), "b/src/x.rs".into()])]);
    let rows = [
        ("nothing_under_left_out_folder", sparse, Some(("b/src", below.clone())), None,
            Some((BTreeMap::from([("x".into(), vec!["root/x.rs".into()])]), BTreeSet::new())), None, vec!["root", "b/src"]),
        ("nothing_below_root", present, Some(("b/src", below.clone())), None, None, Some(below), vec!["root", "b/src"]),
        ("nothing_at_root", present, Some(("root", root.clone())), None, None, Some(root), vec!["root"]),
        ("cut_first", present, Some(("root", cut.clone())), None, Some((BTreeMap::new(), BTreeSet::from(["x".into(), "y".into()]))), None, vec!["root", "b/src"]),
        ("cut_second", present, Some(("b/src", cut)), None, Some((BTreeMap::new(), BTreeSet::from(["x".into(), "y".into()]))), None, vec!["root", "b/src"]),
        ("plain_answers", present, None, None, Some((both_x(), BTreeSet::new())), None, vec!["root", "b/src"]),
        ("one_name_cut_short", present, None, Some(NotReady::CutShort("limit".into())), Some((both_x(), BTreeSet::from(["y".into()]))), None, vec!["root", "b/src"]),
        ("one_name_stale", present, None, Some(stale.clone()), None, Some(TingError::NotReady(stale)), vec!["root"]),
    ];
    let mut failures = Vec::new();
    for (name, left_out, error, y, expected, expected_error, asked) in rows {
        let result = std::panic::catch_unwind(|| {
            let ting = Answers { error, y, asked: Mutex::new(Vec::new()) };
            let failed = OnceLock::new();
            let names = ["x".into(), "y".into()];
            let unders = ["root".into(), "b/src".into()];
            let actual = super::ask_ting(&ting, &names, false, &unders, |_| true, left_out, &failed);
            assert_eq!(actual, expected, "{name}: answer");
            assert_eq!(failed.get(), expected_error.as_ref(), "{name}: failure");
            assert_eq!(*ting.asked.lock().unwrap(), asked, "{name}: questions");
        });
        if result.is_err() { failures.push(name); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
