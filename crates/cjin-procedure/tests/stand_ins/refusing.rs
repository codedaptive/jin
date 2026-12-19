// codechi:test rit
use cjin_rows::Row;
use cjin_store::*;
use std::collections::{BTreeSet, HashMap};
use store_memory::Memory;

pub struct Refusing<'a>(pub &'a Memory, pub bool, pub &'a std::sync::Mutex<Vec<String>>, pub &'a Option<String>, pub &'a Option<String>,
    pub &'a Option<(&'static str, String)>, pub &'a Option<String>, pub std::sync::Mutex<Option<String>>, pub std::sync::Mutex<bool>, pub &'a [String],
    pub &'a Option<String>, pub &'a std::sync::Mutex<Vec<(i64, Option<Holder>)>>, pub &'a std::sync::Mutex<Vec<Prune>>);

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
        if !self.1 {
            let saved = save(self.0);
            if saved.is_ok() { *self.8.lock().unwrap() = true; }
            return saved;
        }
        Err(format!("{REFUSED_RECEIPT}a result it holds is disputed."))
    }
}

impl Receipts for Refusing<'_> {
    fn save_receipt(&self, receipt: &Receipt) -> Result<String, String> {
        self.saving("save_receipt", |store| store.save_receipt(receipt))
    }
    fn save_receipt_with_caller_env(&self, receipt: &Receipt, env: &CallerEnv) -> Result<String, String> {
        self.saving("save_receipt_with_caller_env", |store| store.save_receipt_with_caller_env(receipt, env))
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
        check_unusable!(self);
        self.0.save_runs(runs)
    }
    fn save_runs_made_with(&self, runs: &[SavedRun], runner: &str, tools: &[(String, String)]) -> Result<Vec<String>, String> {
        check_unusable!(self);
        self.0.save_runs_made_with(runs, runner, tools)
    }
    fn forget_test(&self, test: &str, keys: &[String]) -> Result<usize, String> {
        check_unusable!(self);
        self.0.forget_test(test, keys)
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
    fn save_inventory(&self, source: &str, key: &str, rows: &[Row], tests: &[String], ignored: &[String]) -> Result<(), String> {
        check_unusable!(self);
        self.0.save_inventory(source, key, rows, tests, ignored)
    }
}

impl History for Refusing<'_> {
    fn start_call(&self, pid: u32, started_ms: i64) -> Result<i64, String> {
        check_unusable!(self);
        self.0.start_call(pid, started_ms)
    }
    fn unclosed_calls(&self) -> Result<Vec<OpenCall>, String> {
        check_unusable!(self);
        self.0.unclosed_calls()
    }
    fn close_call(&self, id: i64, holder: Option<&Holder>) -> Result<(), String> {
        check_unusable!(self);
        self.11.lock().unwrap().push((id, holder.cloned()));
        self.0.close_call(id, holder)
    }
    fn prune(&self, prune: &Prune) -> Result<(), String> {
        check_unusable!(self);
        self.12.lock().unwrap().push(prune.clone());
        self.0.prune(prune)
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
