// codechi:test rit
use cjin_rows::Row;
use cjin_store::*;
use std::collections::{BTreeSet, HashMap};
use store_memory::Memory;

pub struct Refusing<'a>(pub &'a Memory, pub &'a Option<String>, pub &'a std::sync::Mutex<Vec<String>>, pub &'a Option<String>, pub &'a Option<String>,
    pub &'a Option<(&'static str, String)>, pub &'a Option<String>, pub std::sync::Mutex<Option<String>>, pub std::sync::Mutex<bool>, pub &'a [String],
    pub &'a Option<String>, pub &'a ReadWindow);

#[derive(Default)]
pub struct ReadWindow {
    pub recovers: Option<bool>,
    pub after_listing: bool,
    pub listed: std::sync::atomic::AtomicBool,
    pub totals: std::sync::Mutex<Vec<std::time::Duration>>,
    pub prunes: std::sync::atomic::AtomicUsize,
    pub after_save: bool,
    pub saved: std::sync::atomic::AtomicBool,
}

impl Refusing<'_> {
    fn check(&self, method: &str) -> Result<(), String> {
        let mut latched = self.7.lock().unwrap();
        if let Some(reason) = latched.as_ref().or(self.4.as_ref()) {
            return Err(Unusable::new(reason).to_string());
        }
        if let Some((_, reason)) = self.5.as_ref().filter(|(target, _)| *target == method) {
            *latched = Some(reason.clone());
            return Err(Unusable::new(reason).to_string());
        }
        if (self.11.after_save && self.11.saved.load(std::sync::atomic::Ordering::Relaxed))
            || self.11.recovers.is_some_and(|recovers| (!self.11.after_listing || self.11.listed.load(std::sync::atomic::Ordering::Relaxed)) && (!recovers || self.11.totals.lock().unwrap().is_empty())) {
            return Err(Unusable::new("read budget passed").to_string());
        }
        Ok(())
    }
}

macro_rules! check_unusable {
    ($store:ident) => { $store.check("")?; };
    ($store:ident, $method:expr) => { $store.check($method)?; };
}

impl Store for Refusing<'_> {}

impl Refusing<'_> {
    fn saving(&self, method: &str, save: impl FnOnce(&Memory) -> Result<String, String>) -> Result<String, String> {
        check_unusable!(self, method);
        if let Some(error) = self.6 {
            *self.7.lock().unwrap() = Some(error.clone());
            return Err(error.clone());
        }
        if let Some(text) = self.1 {
            return Err(format!("{REFUSED_RECEIPT}{text}"));
        }
        let saved = save(self.0);
        if saved.is_ok() { *self.8.lock().unwrap() = true; }
        saved
    }
}

impl Receipts for Refusing<'_> {
    fn save_receipt(&self, receipt: &Receipt) -> Result<String, String> {
        self.saving("save_receipt", |store| store.save_receipt(receipt))
    }
    fn save_receipt_with_commit(&self, receipt: &Receipt, env: &CallerEnv, config: Option<&str>, commit: Option<&str>) -> Result<String, String> {
        self.saving("save_receipt_with_commit", |store| store.save_receipt_with_commit(receipt, env, config, commit))
    }
    fn receipt_commits_of(&self, node: &str, level: &str) -> Result<Vec<(String, Option<String>)>, String> {
        check_unusable!(self);
        self.0.receipt_commits_of(node, level)
    }
    fn caller_env_of_receipt(&self, id: &str) -> Result<Option<CallerEnv>, String> {
        let method = if *self.8.lock().unwrap() { "caller_env_of_receipt" } else { "" };
        check_unusable!(self, method);
        self.0.caller_env_of_receipt(id)
    }
    fn receipt(&self, id: &str) -> Result<Option<Receipt>, String> {
        let method = if *self.8.lock().unwrap() { "receipt" } else { "" };
        check_unusable!(self, method);
        self.0.receipt(id)
    }
    fn receipt_for(&self, node: &str, level: &str, code: &str) -> Result<Option<Receipt>, String> {
        let method = if node == "zone:b" && *self.8.lock().unwrap() { "kept_children" } else { "receipt_for" };
        check_unusable!(self, method);
        self.0.receipt_for(node, level, code)
    }
    fn latest_receipt(&self, node: &str, level: &str) -> Result<Option<Receipt>, String> {
        check_unusable!(self);
        self.0.latest_receipt(node, level)
    }
}

impl BuildReads for Refusing<'_> {
    fn programs(&self, test: &str) -> Result<BTreeSet<String>, String> {
        check_unusable!(self);
        self.0.programs(test)
    }
    fn learn_program(&self, test: &str, program: &str) -> Result<(), String> {
        check_unusable!(self);
        self.0.learn_program(test, program)
    }
    fn build_reads(&self, unit: &str, artifact: &str) -> Result<Option<Vec<Row>>, String> {
        check_unusable!(self);
        self.0.build_reads(unit, artifact)
    }
    fn save_build_reads(&self, unit: &str, artifact: &str, rows: &[Row]) -> Result<(), String> {
        check_unusable!(self);
        self.0.save_build_reads(unit, artifact, rows)
    }
}

impl Observations for Refusing<'_> {
    fn observations_of(&self, tests: &[String]) -> Result<HashMap<(String, String), Vec<Observation>>, String> {
        check_unusable!(self);
        if let Some(error) = self.3 { return Err(error.clone()); }
        self.0.observations_of(tests)
    }
    fn unsettled_among(&self, prefixes: &[String]) -> Result<BTreeSet<String>, String> {
        check_unusable!(self);
        self.2.lock().unwrap().extend(prefixes.iter().cloned());
        self.0.unsettled_among(prefixes)
    }
    fn output_for(&self, id: &str) -> Result<Option<String>, String> {
        check_unusable!(self);
        if let Some(error) = self.3.as_ref().or(self.10.as_ref()) { return Err(error.clone()); }
        self.0.output_for(id)
    }
    fn save_runs(&self, runs: &[SavedRun]) -> Result<Vec<String>, String> {
        check_unusable!(self, "save_runs");
        let result = self.0.save_runs(runs);
        if result.is_ok() && !runs.is_empty() { self.11.saved.store(true, std::sync::atomic::Ordering::Relaxed); }
        result
    }
    fn save_runs_replacing(&self, runs: &[SavedRun], replaced: &[(String, Vec<String>)], kept: &[String]) -> Result<Vec<String>, String> {
        check_unusable!(self, "save_runs_replacing");
        let result = self.0.save_runs_replacing(runs, replaced, kept);
        if result.is_ok() && !runs.is_empty() { self.11.saved.store(true, std::sync::atomic::Ordering::Relaxed); }
        result
    }
    fn forget_test(&self, test: &str, keys: &[String]) -> Result<usize, String> {
        check_unusable!(self);
        self.0.forget_test(test, keys)
    }
    fn forget_passes(&self, tests: &[(String, Vec<String>)]) -> Result<usize, String> {
        check_unusable!(self);
        self.0.forget_passes(tests)
    }
}

impl RegistrationIndex for Refusing<'_> {
    fn registrations_of(&self, tests: &[String]) -> Result<Registrations, String> {
        check_unusable!(self);
        if let Some(error) = self.3 { return Err(error.clone()); }
        let mut registrations = self.0.registrations_of(tests)?;
        for test in self.9 {
            if let Some(Newest::Usable(key)) = registrations.latest_key.get_mut(test) {
                if let Some(rows) = registrations.by_test.get_mut(test) {
                    rows.remove(key);
                }
                registrations.latest_key.insert(test.clone(), Newest::Unusable);
            }
        }
        Ok(registrations)
    }
    fn rows_of(&self, test: &str, key: &str) -> Result<Vec<Row>, String> {
        check_unusable!(self);
        self.0.rows_of(test, key)
    }
}

impl Paths for Refusing<'_> {
    fn groups_of(&self, wanted: &[(String, String)]) -> Result<HashMap<(String, String), Vec<Row>>, String> {
        check_unusable!(self, "groups_of");
        self.0.groups_of(wanted)
    }
    fn tests_for_paths(&self, name: &str, hash: Option<&str>) -> Result<BTreeSet<(String, String)>, String> {
        check_unusable!(self);
        self.0.tests_for_paths(name, hash)
    }
    fn readers(&self, kind: &str, name: &str) -> Result<BTreeSet<(String, String)>, String> {
        check_unusable!(self);
        self.0.readers(kind, name)
    }
    fn built_from(&self, kind: &str, name: &str, hash: Option<&str>) -> Result<BTreeSet<(String, String)>, String> {
        check_unusable!(self);
        self.0.built_from(kind, name, hash)
    }
}

impl Inventories for Refusing<'_> {
    fn inventories_of(&self, source: &str) -> Result<Vec<StoredInventory>, String> {
        check_unusable!(self);
        self.0.inventories_of(source)
    }
    fn save_inventory_needing(&self, source: &str, key: &str, rows: &[Row], tests: &[String], ignored: &[String],
        needs_features: Option<&std::collections::BTreeMap<String, String>>) -> Result<(), String> {
        check_unusable!(self);
        self.0.save_inventory_needing(source, key, rows, tests, ignored, needs_features)
    }
}

impl History for Refusing<'_> {
    fn read_budget_passed(&self) -> bool {
        self.4.is_none() && self.7.lock().unwrap().is_none() && (
            (self.11.after_save && self.11.saved.load(std::sync::atomic::Ordering::Relaxed))
            || self.11.recovers.is_some_and(|recovers| (!self.11.after_listing || self.11.listed.load(std::sync::atomic::Ordering::Relaxed)) && (!recovers || self.11.totals.lock().unwrap().is_empty()))
        )
    }
    fn read_window(&self, total: std::time::Duration) -> bool {
        let passed = self.read_budget_passed();
        self.11.totals.lock().unwrap().push(total);
        passed
    }
    fn prune_after_stop(&self, prune: &Prune) -> Result<(), String> {
        self.11.prunes.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if !self.read_budget_passed() {
            self.check("")?;
        }
        self.0.prune_after_stop(prune)
    }
    fn pending_of(&self, tests: &[String]) -> Result<PendingTests, String> {
        check_unusable!(self);
        if let Some(error) = self.3 { return Err(error.clone()); }
        self.0.pending_of(tests)
    }
    fn save_pending(&self, test: &str, reason: &str, inputs: &[Row]) -> Result<(), String> {
        check_unusable!(self);
        self.0.save_pending(test, reason, inputs)
    }
    fn clear_pending(&self, tests: &[&str]) -> Result<(), String> {
        check_unusable!(self);
        self.0.clear_pending(tests)
    }
    fn update_faults(&self, completed: &[&str], faults: &Faults) -> Result<Faults, String> {
        check_unusable!(self);
        self.0.update_faults(completed, faults)
    }
    fn save_findings(&self, findings: &[Finding]) -> Result<(), String> {
        check_unusable!(self);
        self.0.save_findings(findings)
    }
    fn save_feedback(&self, kind: &str, tests: &[String], message: &str) -> Result<(), String> {
        check_unusable!(self);
        if let Some(error) = self.6 {
            *self.7.lock().unwrap() = Some(error.clone());
            return Err(error.clone());
        }
        self.0.save_feedback(kind, tests, message)
    }
    fn save_invocation(&self, call: &Invocation) -> Result<(), String> {
        check_unusable!(self);
        self.0.save_invocation(call)
    }
    fn findings(&self) -> Result<Vec<(String, String)>, String> {
        check_unusable!(self);
        self.0.findings()
    }
}
