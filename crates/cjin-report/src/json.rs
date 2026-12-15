//! The machine-readable proof shared by both verbs.
use super::Report;
use serde_json::{json, Value};

impl Report {
    /// Main spec §11 takes precedence over the detail file. Land reads tests[], never units[],
    /// and refusal is a message or null, never an object. Cached answers have no selection reasons.
    pub fn json(&self) -> String {
        let mut tests: Vec<_> = self
            .answered
            .iter()
            .map(|(case, a)| entry(&case.id, Some(&a.result_id), &a.outcome, 0.0, true, &[], &a.message))
            .collect();
        tests.extend(
            self.ran
                .iter()
                .map(|r| entry(&r.case.id, Some(&r.result_id), &r.outcome, r.seconds, false, &r.why, &r.output)),
        );
        tests.extend(
            self.pending
                .iter()
                .map(|(case, why)| entry(&case.id, None, "unproven", 0.0, false, why, "")),
        );
        let mut report = json!({
            "exit": self.exit, "inventory": self.inventory, "answered": self.answered.len(),
            "ran": self.ran.len(), "remaining": self.remaining, "tests": tests, "refusal": self.refusal,
            "findings": self.findings, "feedback": self.feedback.iter().map(|f| f.json()).collect::<Vec<_>>(),
            "receipts": self.receipts, "not_run": self.not_run, "planned": self.planned
        });
        if let Some(b) = &self.batches {
            report["batches"] = json!({"tests": b.tests, "minutes": b.minutes, "count": b.count, "files": b.files});
        }
        report.to_string()
    }
}

/// A pending test has no result id. Only a matching observation counts as an answer.
fn entry(test: &str, id: Option<&str>, outcome: &str, seconds: f64, answered: bool, why: &[String], output: &str) -> Value {
    let mut row = json!({"test": test, "result_id": id, "outcome": outcome, "seconds": seconds,
           "answered": answered, "disputed": outcome == "disputed", "why": why});
    if !matches!(outcome, "pass" | "unproven") && !output.trim().is_empty() {
        row["message"] = json!(output.trim());
    }
    row
}
