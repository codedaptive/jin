//! Claims, completed recordings and the findings shown to the user.
use super::*;
impl Batches for Memory {
    fn claim_batch(&self, kind: &str, me: i64, alive: &dyn Fn(i64) -> bool) -> Result<(), String> {
        let mut state = self.0.lock().unwrap();
        if let Some(&pid) = state.claims.get(kind) {
            if pid != me && alive(pid) {
                return Err(format!("another {kind} run (process {pid}) holds this repository; wait for it to finish"));
            }
        }
        state.claims.insert(kind.into(), me);
        Ok(())
    }
    fn release_batch(&self, kind: &str, me: i64) -> Result<(), String> {
        let mut state = self.0.lock().unwrap();
        if state.claims.get(kind) == Some(&me) {
            state.claims.remove(kind);
        }
        Ok(())
    }
    fn is_recorded(&self, platform: &str) -> Result<bool, String> {
        Ok(self.0.lock().unwrap().recorded.contains(platform))
    }
    fn set_recorded(&self, platform: &str, _tests: i64) -> Result<(), String> {
        self.0.lock().unwrap().recorded.insert(platform.into());
        Ok(())
    }
}
impl History for Memory {
    fn pending_tests(&self) -> Result<PendingTests, String> {
        Ok(self.0.lock().unwrap().pending.clone())
    }
    fn save_pending(&self, test: &str, reason: &str, inputs: &[Row]) -> Result<(), String> {
        self.0.lock().unwrap().pending.insert(test.into(), (reason.into(), inputs.to_vec()));
        Ok(())
    }
    fn clear_pending(&self, tests: &[&str]) -> Result<(), String> {
        let mut state = self.0.lock().unwrap();
        for test in tests {
            state.pending.remove(*test);
        }
        Ok(())
    }
    fn update_faults(&self, completed: &[&str], faults: &Faults) -> Result<Faults, String> {
        let mut state = self.0.lock().unwrap();
        let previous = state.faults.clone();
        state.findings.retain(|(kind, _, tests)| {
            let Some([test]) = tests.as_deref() else { return true };
            kind != REPEATED_FAULT || (!completed.contains(&test.as_str())
                && (!faults.contains_key(test) || previous.get(test) == faults.get(test)))
        });
        for test in completed {
            state.faults.remove(*test);
        }
        state.faults.extend(faults.clone());
        Ok(previous)
    }
    fn save_findings(&self, findings: &[Finding]) -> Result<(), String> {
        let mut state = self.0.lock().unwrap();
        for finding in findings {
            match finding {
                Finding::Feedback { kind, tests, message } => {
                    state.findings.retain(|(k, _, t)| k != kind || t.as_deref() != Some(*tests));
                    state.findings.push(((*kind).into(), message.clone(), Some(tests.to_vec())));
                }
                Finding::Event { kind, message, .. } => state.findings.push(((*kind).into(), message.clone(), None)),
            }
        }
        Ok(())
    }
    fn findings(&self) -> Result<Vec<(String, String)>, String> {
        let state = self.0.lock().unwrap();
        Ok(state.findings.iter().map(|(k, m, _)| (k.clone(), m.clone()))
            .chain(state.pending.values().map(|(m, _)| ("pending".into(), m.clone()))).collect())
    }
    fn save_invocation(&self, c: &Invocation) -> Result<(), String> {
        self.0.lock().unwrap().invocations.push((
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
    }
}
