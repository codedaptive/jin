use super::{bound_message, result_id, CheckDeadline, Report};
use super::{NotKeptReason, Ran};
use serde_json::{json, Value};

impl Report {
    pub fn json(&self) -> String {
        let mut tests: Vec<_> = self
            .answered
            .iter()
            .map(|(case, a)| entry(&case.id, result_id(&a.result_id), &a.outcome, 0.0, true, &[], &a.message))
            .collect();
        tests.extend(self.ran.iter().map(ran_entry));
        tests.extend(
            self.pending
                .iter()
                .map(|(case, why)| entry(&case.id, None, "unproven", 0.0, false, why, "")),
        );
        let skipped = self.skipped();
        let report = json!({
            "exit": self.exit, "inventory": (!self.plan && !self.total_unknown).then_some(self.inventory), "answered": self.answered.len() + self.held,
            "ran": self.ran.len() - skipped.len(), "skipped": skipped, "remaining": self.remaining, "tests": tests, "refusal": self.refusal,
            "fault": self.faults.first().map(cjin_cases::ToolFault::json),
            "check_deadline": self.check_deadline.as_ref().map(CheckDeadline::json),
            "left_out": self.left_out.iter().map(|(test, path)| json!({"test": test, "path": path})).collect::<Vec<_>>(),
            "findings": self.findings, "feedback": self.feedback.iter().map(|f| f.json()).collect::<Vec<_>>(),
            "receipts": self.receipts, "not_run": self.not_run, "planned": self.planned, "size": self.size, "wide": self.wide
        });
        report.to_string()
    }
}

fn ran_entry(r: &Ran) -> Value {
    let mut row = entry(&r.case.id, result_id(&r.result_id), &r.outcome, r.seconds, false, &r.why, &r.output);
    if let Some(not_kept) = &r.not_kept {
        let reason = match not_kept.reason {
            NotKeptReason::Untracked => "untracked",
            NotKeptReason::Changed => "changed",
        };
        row["not_kept"] = json!({"reason": reason, "path": not_kept.path});
    }
    row
}

fn entry(test: &str, id: Option<&str>, outcome: &str, seconds: f64, answered: bool, why: &[String], output: &str) -> Value {
    let mut row = json!({"test": test, "result_id": id, "outcome": outcome, "seconds": seconds,
           "answered": answered, "disputed": outcome == "disputed", "why": why});
    if !matches!(outcome, "pass" | "unproven" | "skipped") && !output.trim().is_empty() {
        row["message"] = Value::String(bound_message(output.trim()));
    }
    row
}
