use super::MissingStore;
use cjin_rows::Row;
use cjin_store::{Faults, Finding, History, Holder, Invocation, OpenCall, PendingTests, Prune};

impl History for MissingStore<'_> {
    fn start_call(&self, pid: u32, started_ms: i64) -> Result<i64, String> {
        self.inner.start_call(pid, started_ms)
    }

    fn unclosed_calls(&self) -> Result<Vec<OpenCall>, String> {
        Ok(self.read(|s| s.unclosed_calls()))
    }

    fn close_call(&self, id: i64, holder: Option<&Holder>) -> Result<(), String> {
        self.write((), |s| s.close_call(id, holder))
    }

    fn prune(&self, prune: &Prune) -> Result<(), String> {
        self.write((), |s| s.prune(prune))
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
