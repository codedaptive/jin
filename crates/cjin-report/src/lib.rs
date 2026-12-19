mod bound_message;
use bound_message::bound_message;
mod json;
#[cfg(test)]
mod json_tests;
mod fault;
pub use fault::Fault;
#[cfg(test)]
mod fault_tests;
pub mod finish;
#[cfg(test)]
mod finish_tests;
use cjin_cases::TestCase;
use serde_json::json;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub outcome: String,
    pub result_id: String,
    pub message: String,
}

pub struct Feedback {
    pub kind: String,
    pub tests: Vec<String>,
    pub nature: String,
    pub recommendation: Option<String>,
}

impl Feedback {
    pub fn text(&self) -> String {
        let head = format!("inefficient tests detected: {}", self.nature);
        match &self.recommendation {
            Some(r) => format!("{head}\nrecommendation: {r}"),
            None => head,
        }
    }

    pub fn json(&self) -> serde_json::Value {
        json!({"kind": self.kind, "tests": self.tests, "nature": self.nature, "recommendation": self.recommendation})
    }
}

pub struct Ran {
    pub case: TestCase,
    pub outcome: String,
    pub why_error: String,
    pub seconds: f64,
    pub result_id: String,
    pub output: String,
    pub rows: Vec<cjin_rows::Row>,
    pub reads: Vec<cjin_rows::Row>,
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
    pub remaining: usize,
    pub pending: Vec<(TestCase, Vec<String>)>,
    pub left_out: Vec<(String, String)>,
    pub size: Option<String>,
    pub default_base: Option<String>,
    pub wide: Option<String>,
    pub fault: Option<Fault>,
    pub refusal: Option<String>,
    pub findings: Vec<String>,
    pub feedback: Vec<Feedback>,
    pub receipts: Vec<String>,
    pub held: usize,
    pub not_run: Vec<String>,
    pub planned: Vec<String>,
    pub plan: bool,
    pub total_unknown: bool,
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
        for r in &self.ran {
            lines.push(format!(
                "ran {:<5} {:.2}s {}{}",
                r.outcome,
                r.seconds,
                r.case.id,
                if r.why_error.is_empty() { String::new() } else { format!(" ({})", r.why_error) }
            ));
            if r.outcome != "pass" {
                lines.extend(bound_message(r.output.trim()).lines().map(|l| format!("    {l}")));
            }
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
        lines.extend(self.pending.iter().map(|(case, why)| format!("not run {} ({})", case.id, why.join(", "))));
        for (name, path) in &self.left_out {
            lines.push(format!("left out {name}: this folder does not hold {path}"));
        }
        lines.extend(self.not_run.iter().map(|line| format!("not run: {line}")));
        if let Some(refusal) = &self.refusal {
            lines.push(format!("refused: {refusal}"));
        }
        lines.extend(self.findings.iter().map(|f| format!("finding: {f}")));
        lines.extend(self.feedback.iter().map(|f| f.text()));
        lines.push(self.summary());
        lines.extend(self.default_base.iter().cloned().chain(self.fault.iter().map(ToString::to_string)));
        lines.join("\n")
    }

    fn summary(&self) -> String {
        let wide = self.wide.as_ref().map_or_else(String::new, |reason| format!("full set, Ting not used: {reason}. "));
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
            self.answered.len() + self.held, self.ran.len(), self.remaining, self.exit)
    }
}
