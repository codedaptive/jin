use super::{bound_message, result_id, Report};
use serde_json::{json, Value};

impl Report {
    pub fn json(&self) -> String {
        let mut tests: Vec<_> = self
            .answered
            .iter()
            .map(|(case, a)| entry(&case.id, result_id(&a.result_id), &a.outcome, 0.0, true, &[], &a.message))
            .collect();
        tests.extend(
            self.ran
                .iter()
                .map(|r| entry(&r.case.id, result_id(&r.result_id), &r.outcome, r.seconds, false, &r.why, &r.output)),
        );
        tests.extend(
            self.pending
                .iter()
                .map(|(case, why)| entry(&case.id, None, "unproven", 0.0, false, why, "")),
        );
        let mut report = json!({
            "exit": self.exit, "inventory": (!self.plan && !self.total_unknown).then_some(self.inventory), "answered": self.answered.len() + self.held,
            "ran": self.ran.len(), "remaining": self.remaining, "tests": tests, "refusal": self.refusal,
            "left_out": self.left_out.iter().map(|(test, path)| json!({"test": test, "path": path})).collect::<Vec<_>>(),
            "findings": self.findings, "feedback": self.feedback.iter().map(|f| f.json()).collect::<Vec<_>>(),
            "receipts": self.receipts, "not_run": self.not_run, "planned": self.planned, "size": self.size,
            "default_base": self.default_base, "wide": self.wide
        });
        if let Some(fault) = &self.fault {
            report["fault"] = json!({"reason": fault.reason, "slower_path": fault.slower_path});
        }
        report.to_string()
    }
}

fn entry(test: &str, id: Option<&str>, outcome: &str, seconds: f64, answered: bool, why: &[String], output: &str) -> Value {
    let mut row = json!({"test": test, "result_id": id, "outcome": outcome, "seconds": seconds,
           "answered": answered, "disputed": outcome == "disputed", "why": why});
    if !matches!(outcome, "pass" | "unproven") && !output.trim().is_empty() {
        row["message"] = Value::String(bound_message(output.trim()));
    }
    row
}
