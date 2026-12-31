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
    unread_receipt: Option<(String, String, String)>,
    unread: Mutex<Vec<Unread>>,
}

impl<'a> Counting<'a> {
    #[allow(dead_code)]
    pub fn new(memory: &'a Memory) -> Self {
        Self { memory, writes: Mutex::default(), holds: Mutex::default(), refuse: false, refuse_from: None,
            unread_receipt: None, unread: Mutex::default() }
    }

    #[allow(dead_code)]
    pub fn refusing(memory: &'a Memory) -> Self {
        Self { refuse: true, ..Self::new(memory) }
    }

    #[allow(dead_code)]
    pub fn refusing_from(memory: &'a Memory, call: &'static str) -> Self {
        Self { refuse_from: Some(call), ..Self::new(memory) }
    }

    #[allow(dead_code)]
    pub fn with_unread_receipt(mut self, node: &str, level: &str, reason: &str) -> Self {
        self.unread_receipt = Some((node.into(), level.into(), reason.into()));
        self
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

    read!(first_commit() -> FirstCommit);
}

impl Receipts for Counting<'_> {
    read!(receipt(id: &str) -> Option<Receipt>);
    fn receipt_for(&self, node: &str, level: &str, code: &str) -> Result<Option<Receipt>, String> {
        if let Some((_, _, reason)) = self.unread_receipt.as_ref().filter(|(n, l, _)| n == node && l == level) {
            let entry = Unread { kind: UnreadKind::Receipt, name: format!("{node} {level} {code}"), reason: reason.clone() };
            let mut unread = self.unread.lock().unwrap();
            if !unread.contains(&entry) { unread.push(entry); }
            return Ok(None);
        }
        self.memory.receipt_for(node, level, code)
    }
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
    read!(build_writes(unit: &str) -> Option<Vec<String>>);
    record!(learn_program(test: &str, program: &str) -> ());
    record!(save_build_reads(unit: &str, artifact: &str, rows: &[Row]) -> ());
    record!(save_build_writes(unit: &str, files: &[String]) -> ());
}

impl Observations for Counting<'_> {
    read!(observations_of(tests: &[String]) -> HashMap<(String, String), Vec<Recorded>>);
    read!(unsettled_among(prefixes: &[String]) -> BTreeSet<String>);
    read!(output_for(id: &str) -> Option<String>);
    read!(observation_of(id: &str) -> Option<StoredObservation>);
    record!(save_runs(runs: &[SavedRun], files: &[FileTime<'_>]) -> Vec<String>);
    record!(save_runs_made_with(
        runs: &[SavedRun], runner: &str, root: &str, tools: &[(String, String)], files: &[FileTime<'_>]
    ) -> Vec<String>);
    record!(save_run(run: &SavedRun, files: &[FileTime<'_>]) -> String);
    record!(save_runs_replacing(
        runs: &[SavedRun], runner: &str, root: &str, tools: &[(String, String)],
        replaced: &[(String, Vec<String>)], kept: &[String], files: &[FileTime<'_>]
    ) -> Vec<String>);
    record!(forget_test(test: &str, keys: &[String], because: Option<&str>) -> usize);
    record!(clear_tests(tests: &[String]) -> usize);
}

impl RegistrationIndex for Counting<'_> {
    read!(registrations_of(tests: &[String]) -> Registrations);
    read!(latest_keys(tests: &[String]) -> HashMap<String, Newest>);
    read!(rows_of(test: &str, key: &str) -> Vec<Row>);
    read!(file_times_of(files: &[(String, String)]) -> HashMap<(String, String), i64>);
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
        source: &str, key: &str, rows: &[Row], tests: &[String], ignored: &[String],
        needs_features: Option<&BTreeMap<String, String>>, test_files: &[(String, String)]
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
        let mut unread = self.memory.unread_calls();
        unread.extend(self.unread.lock().unwrap().iter().cloned());
        unread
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
