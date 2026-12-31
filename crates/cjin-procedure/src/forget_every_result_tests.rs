// codechi:test zut
use super::forget_every_result;
use cjin_store::{FileTime, Observations, Recorded, SavedRun, StoredObservation};
use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use store_memory::{Damage, Memory};

#[derive(Default)]
struct Recording {
    memory: Memory,
    cleared: RefCell<Vec<Vec<String>>>,
    refuse: bool,
}

impl Observations for Recording {
    fn observations_of(&self, tests: &[String]) -> Result<HashMap<(String, String), Vec<Recorded>>, String> {
        self.memory.observations_of(tests)
    }
    fn unsettled_among(&self, prefixes: &[String]) -> Result<BTreeSet<String>, String> {
        self.memory.unsettled_among(prefixes)
    }
    fn output_for(&self, id: &str) -> Result<Option<String>, String> {
        self.memory.output_for(id)
    }
    fn observation_of(&self, id: &str) -> Result<Option<StoredObservation>, String> {
        self.memory.observation_of(id)
    }
    fn save_runs(&self, runs: &[SavedRun], files: &[FileTime<'_>]) -> Result<Vec<String>, String> {
        self.memory.save_runs(runs, files)
    }
    fn save_runs_made_with(
        &self, runs: &[SavedRun], runner: &str, root: &str, tools: &[(String, String)], files: &[FileTime<'_>],
    ) -> Result<Vec<String>, String> {
        self.memory.save_runs_made_with(runs, runner, root, tools, files)
    }
    fn forget_test(&self, test: &str, keys: &[String], because: Option<&str>) -> Result<usize, String> {
        self.memory.forget_test(test, keys, because)
    }
    fn save_runs_replacing(
        &self, runs: &[SavedRun], runner: &str, root: &str, tools: &[(String, String)],
        replaced: &[(String, Vec<String>)], kept: &[String], files: &[FileTime<'_>],
    ) -> Result<Vec<String>, String> {
        self.memory.save_runs_replacing(runs, runner, root, tools, replaced, kept, files)
    }
    fn clear_tests(&self, tests: &[String]) -> Result<usize, String> {
        self.cleared.borrow_mut().push(tests.to_vec());
        if self.refuse { return Err(cjin_store::ReadOnlyRefusal::new("clear_tests").into()); }
        self.memory.clear_tests(tests)
    }
}

#[test]
fn forget_every_result_reports_a_read_only_refusal() {
    let store = Recording { refuse: true, ..Recording::default() };
    assert_eq!(forget_every_result(&store, &["t".into()]), Err("4:a write reached a store Jin opened read-only and the store refused it (clear_tests).\ntool fault: internal; slower path: the tests run by their own tool, without Jin".into()));
    assert_eq!(*store.cleared.borrow(), vec![vec!["t".to_string()]]);
}

#[test]
fn forget_every_result_clears_every_record_of_the_named_tests() {
    let store = Recording::default();
    let save = |test, key, outcome| store.save_run(&SavedRun {
        test, key, rows: &[], duration_ms: Some(1), platform: "local", outcome, output: "log", caller: "",
        group: None, reason: None,
    }, &[]).unwrap();
    save("t", "holds", "pass");
    save("t", "failed", "fail");
    save("t", "lost", "error");
    let bad = save("t", "bad", "pass");
    save("t", "", "pass");
    save("u", "holds", "pass");
    assert_eq!(store.memory.lose(Damage::SetGone { test: "t".into(), key: "lost".into() }), Ok(true));
    assert_eq!(store.memory.lose(Damage::Unreadable { id: bad, reason: "bad reason".into() }), Ok(true));
    let keys_of = |test: &str| -> BTreeSet<String> {
        store.observations_of(&[test.into()]).unwrap().into_keys().map(|(_, key)| key).collect()
    };
    assert_eq!(keys_of("t"), BTreeSet::from(["", "bad", "failed", "holds", "lost"].map(String::from)));

    assert_eq!(forget_every_result(&store, &["t".into()]), Ok(()));

    assert_eq!(*store.cleared.borrow(), vec![vec!["t".to_string()]]);
    assert_eq!(keys_of("t"), BTreeSet::new());
    assert_eq!(keys_of("u"), BTreeSet::from(["holds".to_string()]));
}
