//! Reports for prove and proven.
mod json;
pub mod finish;
use cjin_cases::TestCase;
use serde_json::json;

/// What the observations of a test's matching registrations say: `pass`, `fail`, `error` or `disputed`, and the
/// newest observation's id (the result id).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub outcome: String,
    pub result_id: String,
    /// Output from a matching failure, including any captured child traceback.
    pub message: String,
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
        let head = format!("inefficient tests detected: {}", self.nature);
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
    /// What it read and what it was built from (its result's group).
    pub rows: Vec<cjin_rows::Row>,
    /// What it was seen to read while it ran alone, a file also compiled into it included (ruling 69).
    pub reads: Vec<cjin_rows::Row>,
    /// The files it was built from, apart from what it read (ruling 57: never a read outside its zone).
    pub compiled: std::collections::BTreeSet<String>,
    pub why: Vec<String>,
    pub duration_ms: i64,
}

/// The whole result of one proof request.
#[derive(Default)]
pub struct Report {
    pub exit: i32,
    pub inventory: usize,
    pub answered: Vec<(TestCase, Answer)>,
    pub ran: Vec<Ran>,
    pub remaining: usize,
    /// Tests that still need a result, with the reasons they were selected.
    pub pending: Vec<(TestCase, Vec<String>)>,
    /// The size of what the proof runs, or would run with `--plan`, said before anything runs (ruling 48).
    pub size: Option<String>,
    pub refusal: Option<String>,
    pub findings: Vec<String>,
    pub feedback: Vec<Feedback>,
    /// Each node and level answered from its receipt, one line each.
    pub receipts: Vec<String>,
    /// How many tests the receipts that held stand for: each counts as answered (ruling 85).
    pub held: usize,
    /// What was not run and why: a level blocked by the one below it, a test written in a product file, one line each.
    pub not_run: Vec<String>,
    /// With `--plan`, what would run and why, one line each.
    pub planned: Vec<String>,
    /// Whether this is a `--plan` report: nothing ran, and how many tests would run is said by `size` alone.
    pub plan: bool,
    /// Whether how many tests there are is not known (a listing failed): `inventory` is then never printed.
    pub total_unknown: bool,
}

impl Report {
    /// The report for a person, in this order: what ran and its outcome; what was answered from a receipt or a stored
    /// result; what was not run and why; what Jin refused and the fix; then the findings and one summary line.
    pub fn text(&self) -> String {
        let mut lines: Vec<String> = self.size.iter().cloned().collect();
        for r in &self.ran {
            lines.push(format!(
                "ran {:<5} {:.2}s {}{}",
                r.outcome,
                r.seconds,
                r.case.id,
                if r.why_error.is_empty() { String::new() } else { format!(" ({})", r.why_error) }
            ));
            if r.outcome != "pass" {
                lines.extend(r.output.trim().lines().map(|l| format!("    {l}")));
            }
        }
        lines.extend(self.receipts.iter().map(|line| format!("held {line}")));
        for (c, a) in &self.answered {
            lines.push(format!("answered {} {} (result {})", a.outcome, c.id, a.result_id));
            lines.extend(a.message.trim().lines().filter(|_| a.outcome != "pass").map(|l| format!("    {l}")));
        }
        lines.extend(self.planned.iter().map(|line| {
            let said = line.split_once(": ").map_or("", |(_, said)| said);
            let known = !["no test", "not yet known", "its tests cannot be known"].iter().any(|word| said.starts_with(word));
            format!("{} {line}", if known { "would run" } else { "plan" })
        }));
        lines.extend(self.pending.iter().map(|(case, why)| format!("not run {} ({})", case.id, why.join(", "))));
        lines.extend(self.not_run.iter().map(|line| format!("not run: {line}")));
        if let Some(refusal) = &self.refusal {
            lines.push(format!("refused: {refusal}"));
        }
        lines.extend(self.findings.iter().map(|f| format!("finding: {f}")));
        lines.extend(self.feedback.iter().map(|f| f.text()));
        if self.plan {
            let size = if self.size.is_some() { "how many tests would run is the size line's to say" } else { "nothing would run" };
            lines.push(format!("plan: nothing was listed, run or written; {size}. exit {}", self.exit));
            return lines.join("\n");
        }
        let total = if self.total_unknown { "how many tests there are is not yet known".to_string() } else { format!("{} tests", self.inventory) };
        let by_receipt = if self.held > 0 { format!(" ({} by receipt)", self.held) } else { String::new() };
        lines.push(format!("{total}: {} answered{by_receipt}, {} ran, {} remaining. exit {}", self.answered.len() + self.held, self.ran.len(), self.remaining, self.exit));
        lines.join("\n")
    }
}
