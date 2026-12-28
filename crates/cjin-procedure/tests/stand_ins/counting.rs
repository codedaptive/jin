// codechi:test rit
use cjin_rows::Row;
use cjin_store::*;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Mutex;
use store_memory::Memory;

pub struct Counting<'a> {
    memory: &'a Memory,
    writes: Mutex<Vec<String>>,
    holds: Mutex<Vec<(Vec<String>, Vec<String>, Vec<(String, String)>)>>,
    refuse: bool,
    refuse_from: Option<&'static str>,
}

impl<'a> Counting<'a> {
    #[allow(dead_code)]
    pub fn new(memory: &'a Memory) -> Self {
        Self { memory, writes: Mutex::default(), holds: Mutex::default(), refuse: false, refuse_from: None }
    }

    #[allow(dead_code)]
    pub fn refusing(memory: &'a Memory) -> Self {
        Self { memory, writes: Mutex::default(), holds: Mutex::default(), refuse: true, refuse_from: None }
    }

    #[allow(dead_code)]
    pub fn refusing_from(memory: &'a Memory, call: &'static str) -> Self {
        Self { memory, writes: Mutex::default(), holds: Mutex::default(), refuse: false, refuse_from: Some(call) }
    }

    fn record(&self, call: &str) -> bool {
        let mut writes = self.writes.lock().unwrap();
        writes.push(call.into());
        self.refuse || self.refuse_from.is_some_and(|name| writes.iter().any(|write| write == name))
    }

    #[allow(dead_code)]
    pub fn into_writes(self) -> Vec<String> {
        self.writes.into_inner().unwrap()
    }

    #[allow(dead_code)]
    pub fn into_holds(self) -> Vec<(Vec<String>, Vec<String>, Vec<(String, String)>)> {
        self.holds.into_inner().unwrap()
    }
}

macro_rules! read {
    ($name:ident($($arg:ident: $ty:ty),*) -> $output:ty) => {
        fn $name(&self, $($arg: $ty),*) -> Result<$output, String> {
            self.memory.$name($($arg),*)
        }
    };
}

macro_rules! record {
    ($name:ident($($arg:ident: $ty:ty),*) -> $output:ty) => {
        fn $name(&self, $($arg: $ty),*) -> Result<$output, String> {
            if self.record(stringify!($name)) {
                return Err(ReadOnlyRefusal::new(stringify!($name)).into());
            }
            self.memory.$name($($arg),*)
        }
    };
}

impl Store for Counting<'_> {
    fn set_aside(&self) -> Option<SetAside> {
        None
    }

    read!(first_commit() -> Option<String>);
}

impl Receipts for Counting<'_> {
    read!(receipt(id: &str) -> Option<Receipt>);
    read!(receipt_for(node: &str, level: &str, code: &str) -> Option<Receipt>);
    read!(latest_receipt(node: &str, level: &str) -> Option<Receipt>);
    read!(latest_states(node: &str, level: &str) -> Option<States>);
    read!(caller_env_of_receipt(id: &str) -> Option<CallerEnv>);
    read!(config_digest_of_receipt(id: &str) -> Option<String>);
    record!(save_receipt(receipt: &Receipt) -> String);
    record!(save_receipt_with_caller_env(receipt: &Receipt, env: &CallerEnv) -> String);
    record!(save_receipt_with_config(receipt: &Receipt, env: &CallerEnv, digest: &str) -> String);
}

impl BuildReads for Counting<'_> {
    read!(programs(test: &str) -> BTreeSet<String>);
    read!(build_reads(unit: &str, artifact: &str) -> Option<Vec<Row>>);
    read!(build_writes(unit: &str) -> Vec<String>);
    record!(learn_program(test: &str, program: &str) -> ());
    record!(save_build_reads(unit: &str, artifact: &str, rows: &[Row]) -> ());
    record!(save_build_writes(unit: &str, files: &[String]) -> ());
}

impl Observations for Counting<'_> {
    read!(observations_of(tests: &[String]) -> HashMap<(String, String), Vec<Recorded>>);
    read!(unsettled_among(prefixes: &[String]) -> BTreeSet<String>);
    read!(output_for(id: &str) -> Option<String>);
    read!(observation_of(id: &str) -> Option<StoredObservation>);
    record!(save_runs(runs: &[SavedRun]) -> Vec<String>);
    record!(save_runs_made_with(runs: &[SavedRun], runner: &str, root: &str, tools: &[(String, String)]) -> Vec<String>);
    record!(save_run(run: &SavedRun) -> String);
    record!(save_runs_replacing(
        runs: &[SavedRun], runner: &str, root: &str, tools: &[(String, String)], replaced: &[(String, Vec<String>)], kept: &[String]
    ) -> Vec<String>);
    record!(forget_test(test: &str, keys: &[String], because: Option<&str>) -> usize);
    record!(clear_tests(tests: &[String]) -> usize);
}

impl RegistrationIndex for Counting<'_> {
    read!(registrations_of(tests: &[String]) -> Registrations);
    read!(latest_keys(tests: &[String]) -> HashMap<String, Newest>);
    read!(rows_of(test: &str, key: &str) -> Vec<Row>);
}

impl Paths for Counting<'_> {
    read!(groups_of(wanted: &[(String, String)]) -> HashMap<(String, String), Vec<Row>>);
    read!(tests_for_paths(name: &str, hash: Option<&str>) -> BTreeSet<(String, String)>);
    read!(readers(kind: &str, name: &str) -> BTreeSet<(String, String)>);
    read!(built_from(kind: &str, name: &str, hash: Option<&str>) -> BTreeSet<(String, String)>);
}

impl Inventories for Counting<'_> {
    read!(inventories_of(source: &str) -> Vec<StoredInventory>);
    record!(save_inventory_needing(
        source: &str, key: &str, rows: &[Row], tests: &[String], ignored: &[String], needs_features: Option<&BTreeMap<String, String>>
    ) -> ());
    record!(save_failed_inventory(source: &str, key: &str, rows: &[Row], failure: &str) -> ());
}

impl History for Counting<'_> {
    fn read_budget_passed(&self) -> bool {
        self.memory.read_budget_passed()
    }
    fn read_window(&self, total: std::time::Duration) -> bool {
        self.memory.read_window(total)
    }
    read!(pending_of(tests: &[String]) -> PendingTests);
    read!(findings() -> Vec<(String, String)>);
    read!(unclosed_calls() -> Vec<OpenCall>);
    fn unread_calls(&self) -> Vec<Unread> {
        self.memory.unread_calls()
    }
    record!(save_pending(test: &str, reason: &str, inputs: &[Row]) -> ());
    record!(clear_pending(tests: &[&str]) -> ());
    record!(update_faults(completed: &[&str], faults: &Faults) -> Faults);
    record!(save_findings(findings: &[Finding]) -> ());
    record!(save_feedback(kind: &str, tests: &[String], message: &str) -> ());
    record!(save_finding(kind: &str, test: &str, files: &[String], message: &str) -> ());
    record!(save_invocation(call: &Invocation) -> ());
    record!(start_call(start: &CallStart) -> ());
    record!(close_call(holder: Option<&Holder>) -> ());
    fn hold_answered(&self, results: &[String], receipts: &[String], listings: &[(String, String)]) -> Result<(), String> {
        if self.record("hold_answered") {
            return Err(ReadOnlyRefusal::new("hold_answered").into());
        }
        self.holds.lock().unwrap().push((results.to_vec(), receipts.to_vec(), listings.to_vec()));
        self.memory.hold_answered(results, receipts, listings)
    }
    record!(prune(request: &Prune) -> ());
    record!(prune_all(prune: &Prune) -> Pruned);
    record!(prune_after_stop(prune: &Prune) -> ());
}
