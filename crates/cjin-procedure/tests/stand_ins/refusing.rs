// codechi:test rit
use cjin_rows::Row;
use cjin_store::*;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use store_memory::Memory;

pub struct Refusing<'a>(pub &'a Memory, pub &'a Option<String>, pub &'a std::sync::Mutex<Vec<String>>, pub &'a Option<String>, pub &'a Option<String>,
    pub &'a Option<(&'static str, String)>, pub &'a Option<String>, pub std::sync::Mutex<Option<String>>, pub std::sync::Mutex<bool>, pub &'a [String],
    pub &'a Option<String>, pub &'a super::ReadWindow, pub &'a Option<SetAside>, pub &'a [String], pub &'a [(String, String)]);

impl Refusing<'_> {
    fn check(&self, method: &str) -> Result<(), String> {
        let mut latched = self.7.lock().unwrap();
        if self.11.recovers.is_some() && !self.11.usable_while_passed && !self.11.opened.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(Unusable::new("read budget passed").to_string());
        }
        fault(&latched, self.4)?;
        if let Some((_, reason)) = self.5.as_ref().filter(|(target, _)| *target == method) {
            if self.11.calls_before_failure.fetch_update(
                std::sync::atomic::Ordering::SeqCst, std::sync::atomic::Ordering::SeqCst, |n| n.checked_sub(1),
            ).is_ok() {
                return Ok(());
            }
            self.11.failure_seen.store(true, std::sync::atomic::Ordering::SeqCst);
            if self.11.stop_on_failure {
                cjin_runner::request_stop();
                for _ in &self.11.ends_on_failure {
                    cjin_runner::note_run_end();
                }
            }
            if let Some(clock) = &self.11.bound_on_failure {
                cjin_runner::bound_invocation(std::time::Instant::now());
                clock.store(1, std::sync::atomic::Ordering::SeqCst);
            }
            *latched = Some(reason.clone());
            return Err(Unusable::new(reason).to_string());
        }
        Ok(())
    }
}

fn fault(latched: &Option<String>, unusable: &Option<String>) -> Result<(), String> {
    match latched.as_ref().or(unusable.as_ref()) {
        Some(reason) => Err(Unusable::new(reason).to_string()),
        None => Ok(()),
    }
}

macro_rules! check_unusable {
    ($store:ident) => { $store.check("")?; };
    ($store:ident, $method:expr) => { $store.check($method)?; };
}

impl Store for Refusing<'_> {
    fn set_aside(&self) -> Option<SetAside> {
        self.12.clone()
    }

    fn first_commit(&self) -> Result<FirstCommit, String> {
        check_unusable!(self);
        self.0.first_commit()
    }
}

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
    fn save_receipt_with_caller_env(&self, receipt: &Receipt, env: &CallerEnv) -> Result<String, String> {
        self.saving("save_receipt_with_caller_env", |store| store.save_receipt_with_caller_env(receipt, env))
    }
    fn save_receipt_with_config(&self, receipt: &Receipt, env: &CallerEnv, config_digest: &str) -> Result<String, String> {
        let mut attempts = self.11.receipt_attempts.lock().unwrap();
        let key = (receipt.node.clone(), receipt.level.clone());
        attempts.push(key.clone());
        if self.11.refuse_receipt.as_ref() == Some(&key) && attempts.iter().filter(|entry| **entry == key).count() == 1 {
            return Err(format!("{REFUSED_RECEIPT}the code no longer holds."));
        }
        if self.11.fail_receipt_attempt == Some(attempts.len()) {
            return Err(Unusable::new("second receipt write failed").to_string());
        }
        drop(attempts);
        self.saving("save_receipt_with_config", |store| store.save_receipt_with_config(receipt, env, config_digest))
    }
    fn config_digest_of_receipt(&self, id: &str) -> Result<Option<String>, String> {
        let method = if *self.8.lock().unwrap() { "config_digest_of_receipt" } else { "" };
        check_unusable!(self, method);
        self.0.config_digest_of_receipt(id)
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
    fn build_writes(&self, unit: &str) -> Result<Option<Vec<String>>, String> {
        check_unusable!(self);
        self.0.build_writes(unit)
    }
    fn save_build_writes(&self, unit: &str, files: &[String]) -> Result<(), String> {
        check_unusable!(self);
        self.0.save_build_writes(unit, files)
    }
}

impl Observations for Refusing<'_> {
    fn observations_of(&self, tests: &[String]) -> Result<HashMap<(String, String), Vec<Recorded>>, String> {
        check_unusable!(self);
        if let Some(error) = self.3 { return Err(error.clone()); }
        let mut observations = self.0.observations_of(tests)?;
        for recorded in observations.values_mut().flatten() {
            if let Recorded::Read(row) = recorded {
                if let Some((_, reason)) = self.14.iter().find(|(id, _)| id == &row.id) {
                    *recorded = Recorded::Damaged(DamagedRecord { time: row.time, id: row.id.clone(), reason: reason.clone() });
                }
            }
        }
        Ok(observations)
    }
    fn unsettled_among(&self, prefixes: &[String]) -> Result<BTreeSet<String>, String> {
        check_unusable!(self);
        self.2.lock().unwrap().extend(prefixes.iter().cloned());
        self.0.unsettled_among(prefixes)
    }
    fn output_for(&self, id: &str) -> Result<Option<String>, String> {
        check_unusable!(self);
        if let Some(error) = self.3.as_ref().or(self.10.as_ref()).or_else(|| self.11.unreadable_outputs.get(id)) { return Err(error.clone()); }
        self.0.output_for(id)
    }
    fn observation_of(&self, id: &str) -> Result<Option<StoredObservation>, String> {
        check_unusable!(self);
        self.0.observation_of(id)
    }
    fn save_runs(&self, runs: &[SavedRun], files: &[FileTime<'_>]) -> Result<Vec<String>, String> {
        check_unusable!(self, "save_runs");
        self.0.save_runs(runs, files)
    }
    fn save_runs_made_with(
        &self, runs: &[SavedRun], runner: &str, root: &str, tools: &[(String, String)], files: &[FileTime<'_>],
    ) -> Result<Vec<String>, String> {
        check_unusable!(self, "save_runs");
        self.0.save_runs_made_with(runs, runner, root, tools, files)
    }
    fn save_runs_replacing(
        &self, runs: &[SavedRun], runner: &str, root: &str, tools: &[(String, String)],
        replaced: &[(String, Vec<String>)], kept: &[String], files: &[FileTime<'_>],
    ) -> Result<Vec<String>, String> {
        check_unusable!(self, "save_runs_replacing");
        self.0.save_runs_replacing(runs, runner, root, tools, replaced, kept, files)
    }
    fn clear_tests(&self, tests: &[String]) -> Result<usize, String> {
        check_unusable!(self);
        self.0.clear_tests(tests)
    }
    fn forget_test(&self, test: &str, keys: &[String], because: Option<&str>) -> Result<usize, String> {
        check_unusable!(self);
        self.0.forget_test(test, keys, because)
    }
}

impl RegistrationIndex for Refusing<'_> {
    fn registrations_of(&self, tests: &[String]) -> Result<Registrations, String> {
        check_unusable!(self);
        if let Some(error) = self.3 { return Err(error.clone()); }
        let mut registrations = self.0.registrations_of(tests)?;
        for test in self.9 {
            if let (Some(Newest::Usable(key)), Some(rows)) = (registrations.latest_key.get(test), registrations.by_test.get_mut(test)) {
                rows.remove(key);
            }
        }
        for test in self.9.iter().chain(self.13) {
            if let Some(Newest::Usable(key)) = registrations.latest_key.get(test) {
                if let Some(reason) = self.11.registration_reasons.get(test) {
                    registrations.missing.entry(test.clone()).or_default().insert(key.clone(), reason.clone());
                }
                registrations.latest_key.insert(test.clone(), Newest::Unusable(key.clone()));
            }
        }
        Ok(registrations)
    }
    fn rows_of(&self, test: &str, key: &str) -> Result<Vec<Row>, String> {
        check_unusable!(self);
        self.0.rows_of(test, key)
    }
    fn file_times_of(&self, files: &[(String, String)]) -> Result<HashMap<(String, String), i64>, String> {
        check_unusable!(self);
        self.0.file_times_of(files)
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
    fn save_inventory_needing(
        &self, source: &str, key: &str, rows: &[Row], tests: &[String], ignored: &[String],
        needs_features: Option<&BTreeMap<String, String>>, test_files: &[(String, String)],
    ) -> Result<(), String> {
        check_unusable!(self);
        self.0.save_inventory_needing(source, key, rows, tests, ignored, needs_features, test_files)
    }
    fn save_failed_inventory(&self, source: &str, key: &str, rows: &[Row], failure: &str) -> Result<(), String> {
        check_unusable!(self);
        self.0.save_failed_inventory(source, key, rows, failure)
    }
}

impl History for Refusing<'_> {
    fn unread_calls(&self) -> Vec<Unread> {
        self.0.unread_calls()
    }
    fn start_call(&self, start: &CallStart) -> Result<(), String> {
        check_unusable!(self);
        self.0.start_call(start)
    }
    fn close_call(&self, holder: Option<&Holder>) -> Result<(), String> {
        check_unusable!(self);
        self.0.close_call(holder)
    }
    fn hold_answered(&self, results: &[String], receipts: &[String], listings: &[(String, String)]) -> Result<(), String> {
        check_unusable!(self);
        if let Some((_, reason)) = self.11.hold_fails.as_ref().filter(|(id, _)| results.contains(id) || receipts.contains(id)) {
            return Err(reason.clone());
        }
        self.0.hold_answered(results, receipts, listings)
    }
    fn read_budget_passed(&self) -> bool {
        self.11.recovers.is_some() && !self.11.opened.load(std::sync::atomic::Ordering::SeqCst)
    }
    fn read_window(&self, total: std::time::Duration) -> bool {
        self.11.totals.lock().unwrap().push(total);
        let opens = self.11.recovers.unwrap_or(false);
        if self.11.stop_on_window { cjin_runner::request_stop(); }
        if opens { self.11.opened.store(true, std::sync::atomic::Ordering::SeqCst); }
        opens
    }
    fn prune_after_stop(&self, _: &Prune) -> Result<(), String> {
        self.11.prune_attempts.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if self.11.recovers.is_none() { return Err("prune_after_stop: this store does not prune".into()); }
        if let Some(reason) = &self.11.prune_fails { return Err(reason.clone()); }
        fault(&self.7.lock().unwrap(), self.4)?;
        self.11.prunes.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(())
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
    fn prune(&self, prune: &Prune) -> Result<(), String> {
        check_unusable!(self);
        self.0.prune(prune)
    }
    fn prune_all(&self, prune: &Prune) -> Result<Pruned, String> {
        check_unusable!(self, "prune_all");
        self.0.prune_all(prune)
    }
    fn unclosed_calls(&self) -> Result<Vec<OpenCall>, String> {
        check_unusable!(self);
        self.0.unclosed_calls()
    }
}
