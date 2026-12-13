//! What a prove invocation reports.
pub mod finish;
use cjin_cases::TestCase;
use serde_json::json;

/// What the observations of a test's matching registrations say: `pass`, `fail`, `error` or `disputed`, and the
/// newest observation's id (the result id).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub outcome: String,
    pub result_id: String,
}

/// One kind of inefficiency: the tests, the nature (always given) and the recommendation (None when `jin.toml`
/// turns recommendations off).
pub struct Feedback {
    pub kind: String,
    pub tests: Vec<String>,
    pub nature: String,
    pub recommendation: Option<String>,
}

impl Feedback {
    /// The two lines the model reads.
    pub fn text(&self) -> String {
        let head = if self.kind == "deep" {
            format!("code slop warning: test too deep. Potential bad code structure detected.\n{}", self.nature)
        } else {
            format!("inefficient tests detected: {}", self.nature)
        };
        match &self.recommendation {
            Some(r) => format!("{head}\nrecommendation: {r}"),
            None => head,
        }
    }

    /// Encodes the finding, including a null recommendation when disabled.
    pub fn json(&self) -> serde_json::Value {
        json!({"kind": self.kind, "tests": self.tests, "nature": self.nature, "recommendation": self.recommendation})
    }
}

/// One test that ran.
pub struct Ran {
    pub case: TestCase,
    pub outcome: String,
    pub why_error: String,
    pub seconds: f64,
    pub result_id: String,
    pub output: String,
    pub rows: Vec<cjin_rows::Row>,
    pub why: Vec<String>,
    pub duration_ms: i64,
}

/// The whole result of one `prove`.
#[derive(Default)]
pub struct Report {
    pub exit: i32,
    pub inventory: usize,
    pub answered: Vec<(TestCase, Answer)>,
    pub ran: Vec<Ran>,
    pub remaining: usize,
    pub refusal: Option<String>,
    pub findings: Vec<String>,
    pub feedback: Vec<Feedback>,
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
            lines.push(format!(
                "ran {:<5} {:.2}s {}{}",
                r.outcome,
                r.seconds,
                r.case.id,
                if r.why_error.is_empty() { String::new() } else { format!(" ({})", r.why_error) }
            ));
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
