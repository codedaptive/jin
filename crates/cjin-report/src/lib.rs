mod add_fault;
mod bound_message;
mod check_deadline;
mod cut_list;
mod cut_why;
mod full_set;
pub use check_deadline::CheckDeadline;
pub use full_set::full_set;
pub use bound_message::bound_message;
pub use cut_list::cut_list;
pub use cut_why::cut_why;
mod json;
mod skipped;
#[cfg(test)]
mod cut_list_tests;
#[cfg(test)]
mod cut_why_tests;
#[cfg(test)]
mod finish_tests;
#[cfg(test)]
mod full_set_tests;
#[cfg(test)]
mod json_tests;
#[cfg(test)]
mod text_tests;
pub mod finish;
use cjin_cases::{TestCase, ToolFault};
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
    pub reason: Option<cjin_rows::Reason>,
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

#[derive(Default)]
pub struct Report {
    pub exit: i32,
    pub inventory: usize,
    pub answered: Vec<(TestCase, Answer)>,
    pub ran: Vec<Ran>,
    pub saved: Vec<String>,
    pub remaining: usize,
    pub pending: Vec<(TestCase, Vec<String>)>,
    pub left_out: Vec<(String, String)>,
    pub last_results: std::collections::BTreeMap<String, String>,
    pub size: Option<String>,
    pub check_deadline: Option<CheckDeadline>,
    pub faults: Vec<ToolFault>,
    pub wide: Option<String>,
    pub wide_store: bool,
    pub wide_ting: Option<String>,
    pub refusal: Option<String>,
    pub findings: Vec<String>,
    pub feedback: Vec<Feedback>,
    pub receipts: Vec<String>,
    pub disputed_receipt: bool,
    pub unkept_receipt: bool,
    pub held: usize,
    pub not_run: Vec<String>,
    pub planned: Vec<String>,
    pub plan: bool,
    pub total_unknown: bool,
    pub stopped: bool,
    pub build_failed: bool,
}

fn result_id(id: &str) -> Option<&str> {
    (!id.is_empty()).then_some(id)
}

impl Answer {
    fn append_text(&self, case: &TestCase, lines: &mut Vec<String>) {
        let suffix = result_id(&self.result_id).map_or_else(String::new, |id| format!(" (result {id})"));
        lines.push(format!("answered {} {}{suffix}", self.outcome, case.id));
        if self.outcome != "pass" {
            lines.extend(bound_message(self.message.trim()).lines().map(|l| format!("    {l}")));
        }
    }
}

impl Report {
    pub fn text(&self) -> String {
        let mut lines: Vec<String> = self.size.iter().cloned().collect();
        let skipped = self.skipped();
        for r in self.ran.iter().filter(|r| r.outcome != "skipped") {
            lines.push(format!(
                "ran {:<5} {:.2}s {}{}",
                r.outcome,
                r.seconds,
                r.case.id,
                r.reason.as_ref().map_or(String::new(), |reason| format!(" ({reason})"))
            ));
            lines.extend(bound_message(r.why_error.trim()).lines().map(|l| format!("    {l}")));
            if r.outcome != "pass" {
                lines.extend(bound_message(r.output.trim()).lines().map(|l| format!("    {l}")));
            }
        }
        if !skipped.is_empty() {
            lines.push(format!("skipped {}: {}", skipped.len(), skipped.join(", ")));
        }
        lines.extend(self.receipts.iter().map(|line| format!("held {line}")));
        for (c, a) in &self.answered {
            a.append_text(c, &mut lines);
        }
        lines.extend(self.planned.iter().map(|line| {
            let said = line.split_once(": ").map_or("", |(_, said)| said);
            let known = !["no test", "not yet known", "its tests cannot be known"].iter().any(|word| said.starts_with(word));
            format!("{} {line}", if known { "would run" } else { "plan" })
        }));
        lines.extend(self.pending.iter().map(|(case, why)| format!("not run {} ({})", case.id, cut_why(why).join(", "))));
        for (name, path) in &self.left_out {
            let last = self.last_results.get(name).map_or_else(String::new, |result| format!("; last result: {result}"));
            lines.push(format!("left out {name}: this folder does not hold {path}{last}"));
        }
        lines.extend(self.not_run.iter().map(|line| format!("not run: {line}")));
        if let Some(refusal) = &self.refusal {
            lines.push(format!("refused: {refusal}"));
        }
        lines.extend(self.findings.iter().map(|f| format!("finding: {f}")));
        lines.extend(self.feedback.iter().map(|f| f.text()));
        lines.extend(self.check_deadline.iter().map(CheckDeadline::line));
        lines.push(self.summary(skipped.len()));
        lines.extend(self.faults.iter().skip(1).chain(self.faults.first()).map(ToolFault::line));
        lines.join("\n")
    }

    fn summary(&self, skipped: usize) -> String {
        let wide = self.wide.as_ref().map_or_else(String::new, |reason| {
            format!("{}. ", full_set(reason, self.wide_store, self.wide_ting.as_deref()))
        });
        if self.plan {
            let size = if self.size.is_some() { "how many tests would run is the size line's to say" } else { "nothing would run" };
            return format!("plan: nothing was listed, run or written; {size}. {wide}exit {}", self.exit);
        }
        let total = if self.total_unknown { "how many tests there are is not yet known".to_string() } else { format!("{} tests", self.inventory) };
        let by_receipt = if self.held > 0 { format!(" ({} by receipt)", self.held) } else { String::new() };
        let omitted = match self.left_out.len() {
            0 => String::new(),
            n => format!(", {n} left out"),
        };
        format!("{total}: {} answered{by_receipt}, {} ran, {} remaining{omitted}. {wide}exit {}",
            self.answered.len() + self.held, self.ran.len() - skipped, self.remaining, self.exit)
    }
}
