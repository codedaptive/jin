use super::latch_kind::LatchKind;
use super::MissingStore;
use cjin_rows::Row;
use cjin_store::{Faults, Finding, History, Invocation, PendingTests, Prune, Unusable};
use std::sync::PoisonError;
use std::time::Duration;

impl History for MissingStore<'_> {
    fn read_budget_passed(&self) -> bool {
        let latch = self.unusable.lock().unwrap_or_else(PoisonError::into_inner);
        !matches!(*latch, Some((_, LatchKind::Fault))) && self.inner.read_budget_passed()
    }

    fn read_window(&self, total: Duration) -> bool {
        let mut latch = self.unusable.lock().unwrap_or_else(PoisonError::into_inner);
        if matches!(*latch, Some((_, LatchKind::Fault))) || !self.inner.read_window(total) {
            return false;
        }
        *latch = None;
        true
    }

    fn prune_after_stop(&self, prune: &Prune) -> Result<(), String> {
        if let Some(reason) = self.unusable_reason() {
            if !self.read_budget_passed() {
                return Err(Unusable::new(reason).to_string());
            }
        }
        self.inner.prune_after_stop(prune)
    }

    fn pending_of(&self, tests: &[String]) -> Result<PendingTests, String> {
        Ok(self.read(|s| s.pending_of(tests)))
    }

    fn save_pending(&self, test: &str, reason: &str, inputs: &[Row]) -> Result<(), String> {
        self.write((), |s| s.save_pending(test, reason, inputs))
    }

    fn clear_pending(&self, tests: &[&str]) -> Result<(), String> {
        self.write((), |s| s.clear_pending(tests))
    }

    fn update_faults(&self, completed: &[&str], faults: &Faults) -> Result<Faults, String> {
        self.write(Faults::new(), |s| s.update_faults(completed, faults))
    }

    fn save_findings(&self, findings: &[Finding]) -> Result<(), String> {
        self.write((), |s| s.save_findings(findings))
    }

    fn save_feedback(&self, kind: &str, tests: &[String], message: &str) -> Result<(), String> {
        self.write((), |s| s.save_feedback(kind, tests, message))
    }

    fn save_finding(&self, kind: &str, test: &str, files: &[String], message: &str) -> Result<(), String> {
        self.write((), |s| s.save_finding(kind, test, files, message))
    }

    fn save_invocation(&self, call: &Invocation) -> Result<(), String> {
        self.write((), |s| s.save_invocation(call))
    }

    fn findings(&self) -> Result<Vec<(String, String)>, String> {
        Ok(self.read(|s| s.findings()))
    }
}
