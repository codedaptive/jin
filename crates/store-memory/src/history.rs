use super::*;

fn prune_live(state: &mut State, request: &Prune, live: &Live) -> Result<(), String> {
    let current = request.versions.iter().filter_map(|(runner, tools)| state.version(runner, tools)).collect();
    let (results, receipts, listings) = live_ids::live_ids(state, live);
    prune_receipts::prune_receipts(state, &receipts);
    prune::prune(state, &current, &results, &listings);
    Ok(())
}

impl History for Memory {
    fn start_call(&self, pid: u32, started_ms: i64) -> Result<i64, String> {
        self.access("start_call", false, |state| {
            state.seq += 1;
            state.calls.push((state.seq, pid, started_ms));
            if state.calls.len() > KEPT_CALLS {
                state.calls.remove(0);
            }
            Ok(state.seq)
        })
    }
    fn close_call(&self, id: i64, holder: Option<&Holder>) -> Result<(), String> {
        self.access("close_call", false, |state| {
            state.calls.retain(|call| call.0 != id);
            let listings = std::mem::take(&mut state.call_listings);
            if let Some(holder) = holder {
                let record = Arc::new((holder.clone(), listings));
                state.folders.insert(holder.folder.clone(), record.clone());
                if let Some(commit) = &holder.commit {
                    state.commits.insert(commit.clone(), record);
                }
            }
            Ok(())
        })
    }
    fn prune(&self, request: &Prune) -> Result<(), String> {
        let Some(live) = &request.live else { return Ok(()) };
        self.access("prune", false, |state| prune_live(state, request, live))
    }
    fn prune_all(&self, prune: &Prune) -> Result<Pruned, String> {
        self.access_unbounded(|state| prune_all::prune_all(state, prune))
    }
    fn read_budget_passed(&self) -> bool {
        self.2.budget_only()
    }
    fn read_window(&self, total: std::time::Duration) -> bool {
        let Ok(_state) = self.0.lock() else { return false };
        if !self.2.lift_budget() {
            return false;
        }
        self.deadline().window(total);
        true
    }
    fn prune_after_stop(&self, request: &Prune) -> Result<(), String> {
        self.access_after_stop("prune", |state| match &request.live {
            Some(live) => prune_live(state, request, live),
            None => Ok(()),
        })
    }
    fn unclosed_calls(&self) -> Result<Vec<OpenCall>, String> {
        self.access("unclosed_calls", true, |state| {
            Ok(state.calls.iter().rev().map(|&(id, pid, started_ms)| OpenCall { id, pid, started_ms }).collect())
        })
    }
    fn pending_of(&self, tests: &[String]) -> Result<PendingTests, String> {
        self.access("pending_of", true, |state| Ok(state.pending.iter().filter(|(test, _)| tests.contains(test)).map(|(t, p)| (t.clone(), p.clone())).collect()))
    }
    fn save_pending(&self, test: &str, reason: &str, inputs: &[Row]) -> Result<(), String> {
        self.access("save_pending", false, |state| {
            state.pending.insert(test.into(), (reason.into(), inputs.to_vec()));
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
            for finding in findings {
                state.seq += 1;
                match finding {
                    Finding::Feedback { kind, tests, message } => {
                        state.findings.retain(|(k, _, t, _)| k != kind || t.as_deref() != Some(*tests));
                        state.findings.push(((*kind).into(), message.clone(), Some(tests.to_vec()), state.seq));
                    }
                    Finding::Event { kind, message, .. } => state.findings.push(((*kind).into(), message.clone(), None, state.seq)),
                }
            }
            Ok(())
        })
    }
    fn findings(&self) -> Result<Vec<(String, String)>, String> {
        self.access("findings", true, |state| {
            Ok(state.findings.iter().map(|(k, m, ..)| (k.clone(), m.clone()))
                .chain(state.pending.values().map(|(m, _)| ("pending".into(), m.clone()))).collect())
        })
    }
    fn save_invocation(&self, c: &Invocation) -> Result<(), String> {
        self.access("save_invocation", false, |state| {
            state.seq += 1;
            state.invocations.push((
                state.seq,
                c.caller.into(),
                c.kind.into(),
                c.reason.into(),
                c.picked,
                c.answered,
                c.ran,
                c.refused,
                c.seconds,
            ));
            Ok(())
        })
    }
}
