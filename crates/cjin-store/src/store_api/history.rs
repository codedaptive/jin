use crate::{CallStart, Faults, Finding, Holder, Invocation, OpenCall, PendingTests, Prune, Pruned, Unread};
use cjin_rows::Row;

pub trait History {
    fn pending_of(&self, tests: &[String]) -> Result<PendingTests, String>;
    fn save_pending(&self, test: &str, reason: &str, inputs: &[Row]) -> Result<(), String>;
    fn clear_pending(&self, tests: &[&str]) -> Result<(), String>;
    fn update_faults(&self, completed: &[&str], faults: &Faults) -> Result<Faults, String>;
    fn save_findings(&self, findings: &[Finding]) -> Result<(), String>;
    fn save_feedback(&self, kind: &str, tests: &[String], message: &str) -> Result<(), String> {
        self.save_findings(&[Finding::Feedback { kind, tests, message: message.into() }])
    }
    fn save_finding(&self, kind: &str, test: &str, files: &[String], message: &str) -> Result<(), String> {
        self.save_findings(&[Finding::Event { kind, test, files: files.to_vec(), message: message.into() }])
    }
    fn save_invocation(&self, call: &Invocation) -> Result<(), String>;
    fn findings(&self) -> Result<Vec<(String, String)>, String>;
    fn start_call(&self, start: &CallStart) -> Result<(), String>;
    fn close_call(&self, holder: Option<&Holder>) -> Result<(), String>;
    fn hold_answered(&self, results: &[String], receipts: &[String], listings: &[(String, String)]) -> Result<(), String>;
    fn prune(&self, prune: &Prune) -> Result<(), String>;
    fn prune_all(&self, prune: &Prune) -> Result<Pruned, String>;
    fn read_budget_passed(&self) -> bool;
    fn read_window(&self, total: std::time::Duration) -> bool;
    fn prune_after_stop(&self, prune: &Prune) -> Result<(), String>;
    fn unclosed_calls(&self) -> Result<Vec<OpenCall>, String>;
    fn unread_calls(&self) -> Vec<Unread>;
}
