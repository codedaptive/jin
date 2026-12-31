use super::latch_kind::LatchKind;
use super::MissingStore;
use cjin_rows::Row;
use cjin_store::{CallStart, Faults, Finding, History, Holder, Invocation, OpenCall, PendingTests, Prune, Pruned, Unread, Unusable};
use std::sync::PoisonError;
use std::time::Duration;

impl History for MissingStore<'_> {
    fn start_call(&self, start: &CallStart) -> Result<(), String> {
        self.write((), |s| s.start_call(start))
    }

    fn close_call(&self, holder: Option<&Holder>) -> Result<(), String> {
        self.write((), |s| s.close_call(holder))
    }

    fn hold_answered(&self, results: &[String], receipts: &[String], listings: &[(String, String)]) -> Result<(), String> {
        self.write((), |s| s.hold_answered(results, receipts, listings))
    }

    fn read_budget_passed(&self) -> bool {
        let latch = self.unusable.lock().unwrap_or_else(PoisonError::into_inner);
        !matches!(*latch, Some((_, LatchKind::Fault, _))) && self.inner.read_budget_passed()
    }

    fn read_window(&self, total: Duration) -> bool {
        let mut latch = self.unusable.lock().unwrap_or_else(PoisonError::into_inner);
        if matches!(*latch, Some((_, LatchKind::Fault, _))) || !self.inner.read_window(self.store_window(total)) {
            return false;
        }
        *latch = None;
        true
    }

    fn prune(&self, prune: &Prune) -> Result<(), String> {
        guarded_prune(self, || self.inner.prune(prune))
    }

    fn prune_after_stop(&self, prune: &Prune) -> Result<(), String> {
        guarded_prune(self, || self.inner.prune_after_stop(prune))
    }

    fn prune_all(&self, prune: &Prune) -> Result<Pruned, String> {
        guarded_prune(self, || self.inner.prune_all(prune))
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

    fn unclosed_calls(&self) -> Result<Vec<OpenCall>, String> {
        Ok(self.read(|s| s.unclosed_calls()))
    }

    fn unread_calls(&self) -> Vec<Unread> {
        self.call(|s| s.unread_calls())
    }

    fn save_invocation(&self, call: &Invocation) -> Result<(), String> {
        self.write((), |s| s.save_invocation(call))
    }

    fn findings(&self) -> Result<Vec<(String, String)>, String> {
        Ok(self.read(|s| s.findings()))
    }
}

fn refuse_on_fault(store: &MissingStore) -> Result<(), String> {
    match &*store.unusable.lock().unwrap_or_else(PoisonError::into_inner) {
        Some((reason, LatchKind::Fault, _)) => Err(Unusable::new(reason).to_string()),
        _ => Ok(()),
    }
}

fn guarded_prune<T: Default>(store: &MissingStore, prune: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    store.unless_refused(T::default(), || {
        refuse_on_fault(store)?;
        prune()
    }, |error, _| Err(error))
}
