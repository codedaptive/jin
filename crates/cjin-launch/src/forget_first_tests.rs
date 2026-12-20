// codechi:test zut
use super::forget_first;
use crate::Launch;
use cjin_cases::{TestCase, TestKind};
use cjin_store::{Observations, SavedRun};
use std::collections::BTreeSet;
use std::sync::{Mutex, OnceLock};
use store_memory::Memory;

fn case(id: &str) -> TestCase {
    TestCase { id: id.into(), runner: "py".into(), kind: TestKind::Pytest { node: id.trim_start_matches("py:").into() } }
}

fn save(db: &Memory, test: &str, key: &str) -> String {
    let run = SavedRun {
        test, key, rows: &[], duration_ms: 1, platform: "test", outcome: "pass", output: "", caller: "", group: None,
    };
    db.save_run(&run).unwrap()
}

#[test]
fn forget_first_never_forgets_a_result_saved_earlier_in_the_same_run() {
    let (t, u) = ("py:t.py::t", "py:u.py::u");
    for (label, later) in [("the same unit launched again", &[t][..]), ("a later unit holding the test", &[u, t])] {
        let db = Memory::default();
        save(&db, t, "k");
        let launch = Launch { replacing: true, holding: [(t.into(), vec!["k".into()]), (u.into(), vec!["k".into()])].into(), ..Launch::default() };
        let forgotten = Mutex::new(BTreeSet::new());
        let unusable = OnceLock::new();
        let first = case(t);
        assert!(forget_first(&launch, &db, &[&first], &forgotten, &unusable), "{label}: first unit launches");
        assert_eq!(db.observations_of(&[t.into()]).unwrap().len(), 0, "{label}: the pre-call pass is forgotten");
        let this_run = save(&db, t, "k");
        let cases: Vec<TestCase> = later.iter().map(|id| case(id)).collect();
        let unit: Vec<&TestCase> = cases.iter().collect();
        assert!(forget_first(&launch, &db, &unit, &forgotten, &unusable), "{label}: later unit launches");
        let kept: Vec<String> = db.observations_of(&[t.into()]).unwrap().into_values().flatten().map(|obs| obs.id).collect();
        assert_eq!(kept, [this_run], "{label}: the pass this run saved stays");
        assert!(unusable.get().is_none(), "{label}: store usable");
    }
}
