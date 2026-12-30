#[path = "settle_call.rs"]
mod settle_call;

use super::*;

fn prune_live(
    store: &Memory, state: &mut State, request: &Prune, live: &Live, started: Option<i64>,
) -> Result<(), String> {
    prune_all::prune_all(state, request, live, store.now(), started, &store.8);
    Ok(())
}

impl History for Memory {
    fn start_call(&self, start: &CallStart) -> Result<(), String> {
        let mut tag = self.5.lock().map_err(|e| e.to_string())?;
        if *tag != CallState::Untagged {
            return Err("start_call: this handle already carries a call".into());
        }
        *tag = CallState::Tagged(start.clone());
        Ok(())
    }
    fn close_call(&self, holder: Option<&Holder>) -> Result<(), String> {
        let mut pending = self.9.lock().map_err(|e| e.to_string())?;
        let abandoned = std::mem::take(&mut *pending).active();
        let mut tag = self.5.lock().map_err(|e| e.to_string())?;
        if let CallState::Open(start, id) | CallState::AgedOut(start, id) = &*tag {
            let order = call_order(start, *id);
            let closed = execute::execute(self, "close_call", false, || self.2.held(), |state| {
                if !abandoned && proving(&tag) {
                    state.settle_call(order, start, holder, self.now());
                }
                state.call_holds.remove(id);
                state.calls.remove(&order);
                Ok(())
            });
            if abandoned && closed.is_err() { *tag = CallState::AgedOut(start.clone(), *id); }
            closed?;
        }
        *tag = CallState::Untagged;
        Ok(())
    }
    fn hold_answered(&self, results: &[String], receipts: &[String], listings: &[Key]) -> Result<(), String> {
        let mut tag = self.5.lock().map_err(|e| e.to_string())?;
        if *tag == CallState::Untagged {
            return Ok(());
        }
        self.access_after_stop("hold_answered", |state| {
            let held = Held { results: results.to_vec(), receipts: receipts.to_vec(), listings: listings.to_vec() };
            let wrote = held != Held::default();
            state.call_written(&mut tag, held, wrote, self.now());
            Ok(())
        })
    }
    fn prune(&self, request: &Prune) -> Result<(), String> {
        let Some(live) = &request.live else { return Ok(()) };
        let started = self.5.lock().map_err(|e| e.to_string())?.start().map(|s| s.started_ms);
        execute::execute(self, "prune", false, || self.2.held(), |state| prune_live(self, state, request, live, started))
    }
    fn prune_all(&self, request: &Prune) -> Result<Pruned, String> {
        let Some(live) = &request.live else {
            return Err("prune_all: git did not name the live folders and branches; nothing removed".into());
        };
        let started = self.5.lock().map_err(|e| e.to_string())?.start().map(|s| s.started_ms);
        self.access_pruning(|state| Ok(prune_all::prune_all(state, request, live, self.now(), started, &self.8)))
    }
    fn read_budget_passed(&self) -> bool {
        self.2.budget_only()
    }
    fn read_window(&self, total: std::time::Duration) -> bool {
        if !self.2.lift_budget() {
            return false;
        }
        self.deadline().window(total);
        true
    }
    fn prune_after_stop(&self, request: &Prune) -> Result<(), String> {
        let started = self.5.lock().map_err(|e| e.to_string())?.start().map(|s| s.started_ms);
        self.access_after_stop("prune", |state| match &request.live {
            Some(live) => prune_live(self, state, request, live, started),
            None => Ok(()),
        })
    }
    fn unclosed_calls(&self) -> Result<Vec<OpenCall>, String> {
        self.access("unclosed_calls", true, |state| {
            Ok(state.calls.keys().rev().map(|&(started_ms, pid, id)| OpenCall { id, pid, started_ms }).collect())
        })
    }
    fn unread_calls(&self) -> Vec<Unread> { vec![] }
    fn pending_of(&self, tests: &[String]) -> Result<PendingTests, String> {
        self.access("pending_of", true, |state| {
            Ok(state.pending.iter().filter(|(test, _)| tests.contains(test))
                .map(|(test, (reason, rows, _))| (test.clone(), (reason.clone(), rows.clone()))).collect())
        })
    }
    fn save_pending(&self, test: &str, reason: &str, inputs: &[Row]) -> Result<(), String> {
        self.access("save_pending", false, |state| {
            state.seq += 1;
            state.pending.insert(test.into(), (reason.into(), inputs.to_vec(), (now_ms(), state.seq)));
            Ok(())
        })
    }
    fn clear_pending(&self, tests: &[&str]) -> Result<(), String> {
        self.access("clear_pending", false, |state| {
            for test in tests {
                state.pending.remove(*test);
            }
            Ok(())
        })
    }
    fn update_faults(&self, completed: &[&str], faults: &Faults) -> Result<Faults, String> {
        self.access("update_faults", false, |state| {
            let previous = state.faults.clone();
            state.findings.retain(|(kind, _, tests, _)| {
                let Some([test]) = tests.as_deref() else { return true };
                kind != REPEATED_FAULT || (!completed.contains(&test.as_str())
                    && (!faults.contains_key(test) || previous.get(test) == faults.get(test)))
            });
            for test in completed {
                state.faults.remove(*test);
            }
            state.faults.extend(faults.clone());
            Ok(previous.into_iter().filter(|(test, _)| completed.contains(&test.as_str()) || faults.contains_key(test)).collect())
        })
    }
    fn save_findings(&self, findings: &[Finding]) -> Result<(), String> {
        self.access("save_findings", false, |state| {
            push_findings(state, findings);
            Ok(())
        })
    }
    fn findings(&self) -> Result<Vec<(String, String)>, String> {
        self.access("findings", true, |state| {
            let mut found: Vec<_> = state.findings.iter().map(|(kind, message, _, key)| (*key, kind.as_str(), message))
                .chain(state.pending.values().map(|(reason, _, key)| (*key, "pending", reason))).collect();
            found.sort_by_key(|(key, ..)| *key);
            Ok(found.into_iter().map(|(_, kind, message)| (kind.into(), message.clone())).collect())
        })
    }
    fn save_invocation(&self, c: &Invocation) -> Result<(), String> {
        let start = self.5.lock().map_err(|e| e.to_string())?.start().map(|s| (s.started_ms, s.pid));
        self.access("save_invocation", false, |state| {
            save_invocation::save_invocation(state, c, start);
            Ok(())
        })
    }
}

#[cfg(test)]
#[path = "history_tests.rs"]
mod tests;
