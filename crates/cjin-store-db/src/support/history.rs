use super::predicates::*;
use crate::calls::{readable_call::TypedRow, unmet::{unread_stored, Unmet, LEFT_AS_IT_IS, NOT_SHOWN}};
use crate::observation_reads::feedback_id::feedback_id;
use crate::reads::{decode_rows::decode_rows, finding_owner::finding_owner, next_time::next_time};
use crate::reads::{protected_findings::protected_findings, upsert_findings::upsert_findings};
use crate::Database;
use ccsrv_db::{persistence_kit::StorageRow, Db};
use cjin_store::*;
use std::collections::BTreeSet;

impl History for Database {
    fn start_call(&self, start: &CallStart) -> Result<(), String> {
        self.refuse_read_only("start_call")?;
        let mut state = self.call_state();
        if *state != CallState::Untagged { return Err("start_call: this handle already carries a call".into()); }
        *state = CallState::Tagged(start.clone());
        Ok(())
    }
    fn close_call(&self, holder: Option<&Holder>) -> Result<(), String> { self.close_call_record(holder) }
    fn hold_answered(&self, results: &[String], receipts: &[String], listings: &[(String, String)]) -> Result<(), String> {
        self.refuse_read_only("hold_answered")?;
        if *self.call_state() == CallState::Untagged { return Ok(()); }
        let held = Held { results: results.into(), receipts: receipts.into(), listings: listings.into() };
        self.write_holding("hold_answered", Self::unfaulted, |_, _| Ok(((), Some(held)))).map_err(|e| self.failure("hold_answered", e))
    }
    fn prune(&self, prune: &Prune) -> Result<(), String> { self.prune_walk(prune, Self::marked) }
    fn prune_all(&self, prune: &Prune) -> Result<Pruned, String> { self.prune_all_inner(prune) }
    fn prune_after_stop(&self, prune: &Prune) -> Result<(), String> { crate::pruning::prune_after_stop::prune_after_stop(self, prune) }
    fn read_budget_passed(&self) -> bool { self.3.budget_only() }
    fn read_window(&self, total: std::time::Duration) -> bool {
        if !self.3.lift_budget() { return false; }
        self.deadline().window(total);
        true
    }
    fn unclosed_calls(&self) -> Result<Vec<OpenCall>, String> { self.unclosed_call_records() }
    fn unread_calls(&self) -> Vec<Unread> {
        self.7.lock().unwrap_or_else(|e| e.into_inner()).iter().map(|met| met.unread.clone()).collect()
    }
    fn pending_of(&self, tests: &[String]) -> Result<PendingTests, String> {
        self.check("pending_of", std::time::Instant::now())?;
        let mut out = PendingTests::new();
        for test in tests {
            let which = eq("findings", "id", &feedback_id("pending", test));
            let rows = self.read("pending_of", |store| store.query("findings", Some(&which), &[], None, None).map_err(Db::kit))
                .map_err(|e| self.failure("pending_of", e))?;
            for row in rows {
                match pending(&row) {
                    Ok(entry) => { out.insert(test.clone(), entry); }
                    Err(reason) => self.meet(vec![unread_stored("findings", vec![row.get("id").cloned()], &finding_owner(&row), NOT_SHOWN, &reason)]),
                }
            }
        }
        Ok(out)
    }
    fn save_pending(&self, test: &str, reason: &str, inputs: &[cjin_rows::Row]) -> Result<(), String> {
        self.refuse_read_only("save_pending")?;
        self.marked()?;
        let files = crate::reads::encode_rows::encode_rows(inputs).map_err(|e| self.failure("save_pending", e))?;
        self.write_holding("save_pending", Self::marked, |store, unread| {
            let id = feedback_id("pending", test);
            let (protected, last) = protected_findings(store, &BTreeSet::from([id.clone()]), unread)?;
            if protected.contains(&id) { return Ok(((), None)); }
            let row = values(&[("id", &id), ("kind", "pending"), ("test", test), ("files", &files),
                ("message", reason)], &[("time", next_time(last))]);
            store.upsert("findings", row, &keys(&["id"])).map_err(Db::kit)?;
            Ok(((), Some(Held::default())))
        }).map_err(|e| self.failure("save_pending", e))
    }
    fn clear_pending(&self, tests: &[&str]) -> Result<(), String> {
        self.write_holding("clear_pending", Self::marked, |store, unread| {
            if tests.is_empty() { return Ok(((), None)); }
            let ids = tests.iter().map(|test| feedback_id("pending", test)).collect();
            let (protected, _) = protected_findings(store, &ids, unread)?;
            for id in ids.difference(&protected) {
                store.delete("findings", &eq("findings", "id", id)).map_err(Db::kit)?;
            }
            Ok(((), Some(Held::default())))
        }).map_err(|e| self.failure("clear_pending", e))
    }
    fn update_faults(&self, completed: &[&str], faults: &Faults) -> Result<Faults, String> {
        self.update_fault_records(completed, faults)
    }
    fn save_feedback(&self, kind: &str, tests: &[String], message: &str) -> Result<(), String> {
        self.refuse_read_only("save_feedback")?;
        self.save_findings(&[Finding::Feedback { kind, tests, message: message.into() }])
    }
    fn save_finding(&self, kind: &str, test: &str, files: &[String], message: &str) -> Result<(), String> {
        self.refuse_read_only("save_finding")?;
        self.save_findings(&[Finding::Event { kind, test, files: files.to_vec(), message: message.into() }])
    }
    fn save_findings(&self, findings: &[Finding]) -> Result<(), String> {
        self.marked()?;
        if findings.is_empty() { return Ok(()); }
        self.refuse_read_only("save_findings")?;
        self.write_holding("save_findings", Self::marked, |store, unread| {
            upsert_findings(store, findings, unread)?;
            Ok(((), Some(Held::default())))
        }).map_err(|e| self.failure("save_findings", e))
    }
    fn save_invocation(&self, call: &Invocation) -> Result<(), String> {
        let call_id = self.call_state().start().map(|s| (s.started_ms, s.pid));
        self.write("save_invocation", |store| {
            let id = new_id_since(call_id);
            let row = values(&[("id", &id), ("caller", call.caller), ("kind", call.kind), ("reason", call.reason)],
                &[("picked", call.picked), ("answered", call.answered), ("ran", call.ran), ("refused", call.refused), ("seconds", call.seconds)]);
            store.insert("invocations", row).map(|_| ()).map_err(Db::kit)
        }).map_err(|e| self.failure("save_invocation", e))
    }
    fn findings(&self) -> Result<Vec<(String, String)>, String> {
        self.read("findings", |store| {
            let rows = store.query("findings", None, &[], None, None).map_err(Db::kit)?;
            let mut unread = Vec::new();
            let shown = listing(&rows, &mut unread);
            if !unread.is_empty() { self.meet(unread); }
            Ok(shown)
        }).map_err(|e| self.failure("findings", e))
    }
}

fn pending(row: &StorageRow) -> Result<(String, Vec<cjin_rows::Row>), String> {
    let inputs = decode_rows(row.text_in("test", "test").and(row.text_in("files", "files"))?).map_err(|_| "its files cannot be decoded")?;
    Ok((row.text_in("message", "message")?.into(), inputs))
}

fn finding(row: &StorageRow) -> Result<(String, String), String> {
    row.text_in("id", "id")?;
    let kind = row.text_in("kind", "kind")?;
    let test = row.text_in("test", "test")?;
    if kind == "pending" && !test.is_empty() { return Ok((kind.into(), pending(row)?.0)); }
    row.text_in("files", "files")?;
    Ok((kind.into(), row.text_in("message", "message")?.into()))
}

fn listing(rows: &[StorageRow], unread: &mut Vec<Unmet>) -> Vec<(String, String)> {
    let mut shown = Vec::new();
    for row in rows {
        let mut name = |meaning, reason: String| unread.push(unread_stored(
            "findings", vec![row.get("id").cloned()], &finding_owner(row), meaning, &reason));
        match finding(row) {
            Ok(pair) => shown.push((row.int_in("time", "time").map_err(|why| name(LEFT_AS_IT_IS, why)), pair)),
            Err(why) => name(NOT_SHOWN, why),
        }
    }
    shown.sort_by_key(|(time, _)| *time);
    shown.into_iter().map(|(_, pair)| pair).collect()
}

#[cfg(test)]
#[path = "history_tests.rs"]
mod tests;
