use crate::reads::later_time::later_time;
use super::predicates::*;
use crate::reads::upsert_findings::upsert_findings;
use crate::Database;
use ccsrv_db::{int_of, text_of, Db};
use cjin_store::*;
use crate::observation_reads::feedback_id::feedback_id;

impl History for Database {
    fn start_call(&self, start: &CallStart) -> Result<(), String> {
        self.refuse_read_only("start_call")?;
        let mut state = self.call_state();
        if *state != CallState::Untagged {
            return Err("start_call: this handle already carries a call".into());
        }
        *state = CallState::Tagged(start.clone());
        Ok(())
    }

    fn close_call(&self, holder: Option<&Holder>) -> Result<(), String> { self.close_call_record(holder) }

    fn hold_answered(&self, results: &[String], receipts: &[String], listings: &[(String, String)]) -> Result<(), String> {
        self.refuse_read_only("hold_answered")?;
        if *self.call_state() == CallState::Untagged {
            return Ok(());
        }
        let held = Held { results: results.into(), receipts: receipts.into(), listings: listings.into() };
        self.write_holding("hold_answered", Self::unfaulted, |_, _| Ok(((), Some(held)))).map_err(|e| self.failure("hold_answered", e))
    }

    fn prune(&self, prune: &Prune) -> Result<(), String> { self.prune_walk(prune, Self::marked) }
    fn prune_all(&self, prune: &Prune) -> Result<Pruned, String> { self.prune_all_inner(prune) }
    fn prune_after_stop(&self, prune: &Prune) -> Result<(), String> {
        crate::pruning::prune_after_stop::prune_after_stop(self, prune)
    }
    fn read_budget_passed(&self) -> bool { self.3.budget_only() }
    fn read_window(&self, total: std::time::Duration) -> bool {
        if !self.3.lift_budget() { return false; }
        self.deadline().window(total);
        true
    }

    fn unclosed_calls(&self) -> Result<Vec<OpenCall>, String> {
        self.unclosed_call_records()
    }

    fn unread_calls(&self) -> Vec<Unread> {
        self.7.lock().unwrap_or_else(|e| e.into_inner()).iter().map(|met| met.unread.clone()).collect()
    }

    fn pending_of(&self, tests: &[String]) -> Result<PendingTests, String> {
        self.check("pending_of", std::time::Instant::now())?;
        let mut out = PendingTests::new();
        for test in tests {
            let which = eq("findings", "id", &feedback_id("pending", test));
            let rows = self.read("pending_of", |store| {
                store.query("findings", Some(&which), &[], None, None).map_err(Db::kit)
            }).map_err(|e| self.failure("pending_of", e))?;
            for row in rows {
                let Ok(inputs) = crate::reads::decode_rows::decode_rows(&text_of(&row, "files")) else { continue };
                out.insert(text_of(&row, "test"), (text_of(&row, "message"), inputs));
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
            let Some(time) = later_time(store, None, &id, unread)? else { return Ok(((), None)) };
            let row = values(&[("id", &id), ("kind", "pending"), ("test", test), ("files", &files),
                ("message", reason)], &[("time", time)]);
            store.upsert("findings", row, &keys(&["id"])).map_err(Db::kit)?;
            Ok(((), Some(Held::default())))
        }).map_err(|e| self.failure("save_pending", e))
    }

    fn clear_pending(&self, tests: &[&str]) -> Result<(), String> {
        self.write("clear_pending", |store| {
            for test in tests {
                let id = feedback_id("pending", test);
                store.delete("findings", &eq("findings", "id", &id)).map_err(Db::kit)?;
            }
            Ok(())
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
                let row = values(
                    &[("id", &id), ("caller", call.caller), ("kind", call.kind), ("reason", call.reason)],
                    &[
                        ("picked", call.picked),
                        ("answered", call.answered),
                        ("ran", call.ran),
                        ("refused", call.refused),
                        ("seconds", call.seconds),
                    ],
                );
                store.insert("invocations", row).map(|_| ()).map_err(Db::kit)
            })
            .map_err(|e| self.failure("save_invocation", e))
    }

    fn findings(&self) -> Result<Vec<(String, String)>, String> {
        self.read("findings", |store| {
                let mut rows = store.query("findings", None, &[], None, None).map_err(Db::kit)?;
                rows.sort_by_key(|r| int_of(r, "time"));
                Ok(rows.iter().map(|r| (text_of(r, "kind"), text_of(r, "message"))).collect::<Vec<_>>())
            })
            .map_err(|e| self.failure("findings", e))
    }
}
