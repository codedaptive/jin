// codechi:test zut
use super::forget_every_result;
use cjin_rows::Row;
use cjin_store::{Observations, Recorded, RegistrationIndex, Registrations, SavedRun, StoredObservation};
use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use store_memory::Memory;

#[derive(Default)]
struct Recording {
    memory: Memory,
    calls: RefCell<Vec<String>>,
    missing: Option<(&'static str, &'static str)>,
}

impl RegistrationIndex for Recording {
    fn registrations_of(&self, tests: &[String]) -> Result<Registrations, String> {
        let mut found = self.memory.registrations_of(tests)?;
        if let Some((test, key)) = self.missing {
            found.by_test.get_mut(test).unwrap().remove(key).unwrap();
            found.missing.entry(test.into()).or_default().insert(key.into(), "inputs cannot be read".into());
        }
        Ok(found)
    }
    fn rows_of(&self, test: &str, key: &str) -> Result<Vec<Row>, String> {
        self.memory.rows_of(test, key)
    }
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
    fn save_runs(&self, runs: &[SavedRun]) -> Result<Vec<String>, String> {
        self.memory.save_runs(runs)
    }
    fn save_runs_made_with(
        &self, runs: &[SavedRun], runner: &str, root: &str, tools: &[(String, String)],
    ) -> Result<Vec<String>, String> {
        self.memory.save_runs_made_with(runs, runner, root, tools)
    }
    fn forget_test(&self, test: &str, keys: &[String], because: Option<&str>) -> Result<usize, String> {
        self.calls.borrow_mut().push(format!("forget_test {test}:{}", keys.join(",")));
        self.memory.forget_test(test, keys, because)
    }
    fn save_runs_replacing(
        &self, runs: &[SavedRun], runner: &str, root: &str, tools: &[(String, String)],
        replaced: &[(String, Vec<String>)], kept: &[String],
    ) -> Result<Vec<String>, String> {
        self.memory.save_runs_replacing(runs, runner, root, tools, replaced, kept)
    }
    fn forget_passes(&self, tests: &[(String, Vec<String>)]) -> Result<usize, String> {
        let entries: Vec<_> = tests.iter().map(|(test, keys)| format!("{test}:{}", keys.join(","))).collect();
        self.calls.borrow_mut().push(format!("forget_passes {}", entries.join(" ")));
        self.memory.forget_passes(tests)
    }
}

#[test]
fn forget_every_result_clears_passes_first_then_the_rest() {
    let cases = [
        ("a pass under the holding key and an error under another", None,
            vec![("t", "holds", "pass"), ("t", "other", "error")],
            vec!["forget_passes t:holds,other", "forget_test t:holds,other"]),
        ("only a pass", None, vec![("t", "holds", "pass")], vec!["forget_passes t:holds", "forget_test t:holds"]),
        ("a pass under a missing key and an error under another", Some(("t", "lost")),
            vec![("t", "lost", "pass"), ("t", "other", "error")],
            vec!["forget_passes t:lost,other", "forget_test t:lost,other"]),
        ("every test's passes before any test's errors", None,
            vec![("u", "k", "pass"), ("t", "k", "error")],
            vec!["forget_passes t:k u:k", "forget_test t:k", "forget_test u:k"]),
        ("nothing registered", None, vec![], vec![]),
    ];
    for (label, missing, seeds, calls) in cases {
        let store = Recording { missing, ..Recording::default() };
        for &(test, key, outcome) in &seeds {
            store.save_run(&SavedRun {
                test, key, rows: &[], duration_ms: 1, platform: "local", outcome, output: "log", caller: "",
                group: None, reason: None,
            }).unwrap();
        }
        let tests = ["t".to_string(), "u".to_string()];
        assert_eq!(store.observations_of(&tests).unwrap().len(), seeds.len(), "{label}: seeded");
        assert_eq!(forget_every_result(&store, &tests), Ok(()), "{label}");
        assert!(store.observations_of(&tests).unwrap().is_empty(), "{label}: results left");
        assert_eq!(*store.calls.borrow(), calls, "{label}");
    }
}
