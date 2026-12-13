//! What `prove` prints.

use super::Answer;
use crate::discover::TestCase;
use serde_json::json;

/// One test that ran.
pub struct Ran {
    pub case: TestCase,
    pub outcome: String,
    pub why_error: String,
    pub seconds: f64,
    pub result_id: String,
    pub output: String,
    pub rows: Vec<crate::rows::Row>,
    pub why: Vec<String>,
    pub duration_ms: i64,
}

/// The whole result of one `prove`.
pub struct Report {
    pub exit: i32,
    pub inventory: usize,
    pub answered: Vec<(TestCase, Answer)>,
    pub ran: Vec<Ran>,
    pub remaining: usize,
    pub refusal: Option<String>,
    pub findings: Vec<String>,
    pub feedback: Vec<super::Feedback>,
}

impl Report {
    /// The report as spec section 11's JSON.
    pub fn json(&self) -> String {
        let mut tests: Vec<serde_json::Value> = self
            .answered
            .iter()
            .map(|(c, a)| json!({"test": c.id, "result_id": a.result_id, "outcome": a.outcome, "seconds": 0, "answered": true, "disputed": a.outcome == "disputed"}))
            .collect();
        tests.extend(self.ran.iter().map(|r| json!({"test": r.case.id, "result_id": r.result_id, "outcome": r.outcome, "seconds": r.seconds, "answered": false, "disputed": false})));
        json!({"exit": self.exit, "inventory": self.inventory, "answered": self.answered.len(), "ran": self.ran.len(),
               "remaining": self.remaining, "tests": tests, "refusal": self.refusal, "findings": self.findings,
               "feedback": self.feedback.iter().map(|f| f.json()).collect::<Vec<_>>()})
        .to_string()
    }

    /// The report for a person: each test that ran or did not pass, then one summary line.
    pub fn text(&self) -> String {
        let mut lines = Vec::new();
        for r in &self.ran {
            lines.push(format!("ran {:<5} {:.2}s {}{}", r.outcome, r.seconds, r.case.id, if r.why_error.is_empty() { String::new() } else { format!(" ({})", r.why_error) }));
            if r.outcome != "pass" {
                let tail: Vec<&str> = r.output.lines().rev().take(15).collect();
                lines.extend(tail.into_iter().rev().map(|l| format!("    {l}")));
            }
        }
        for (c, a) in self.answered.iter().filter(|(_, a)| a.outcome != "pass") {
            lines.push(format!("answered {} {} (result {})", a.outcome, c.id, a.result_id));
        }
        if let Some(refusal) = &self.refusal {
            lines.push(format!("refused: {refusal}"));
        }
        lines.extend(self.findings.iter().map(|f| format!("finding: {f}")));
        lines.extend(self.feedback.iter().map(|f| f.text()));
        lines.push(format!(
            "{} tests: {} answered, {} ran, {} remaining. exit {}",
            self.inventory,
            self.answered.len(),
            self.ran.len(),
            self.remaining,
            self.exit
        ));
        lines.join("\n")
    }
}
