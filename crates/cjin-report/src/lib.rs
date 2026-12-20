mod add_fault;
mod add_slower_path;
mod slower_path;
mod slower_reason;
mod slower_reason_tool;
mod slower_reason_word;
pub use slower_path::SlowerPath;
pub use slower_reason::SlowerReason;
#[cfg(test)]
mod add_fault_tests;
#[cfg(test)]
mod add_slower_path_tests;
#[cfg(test)]
mod slower_reason_tool_tests;
#[cfg(test)]
mod slower_reason_word_tests;
mod bound_message;
mod check_deadline;
mod feedback;
mod full_set;
pub use feedback::Feedback;
pub use check_deadline::CheckDeadline;
pub use full_set::full_set;
pub use bound_message::bound_message;
mod json;
mod not_kept;
mod not_kept_reason;
mod ran;
pub use not_kept::NotKept;
pub use not_kept_reason::NotKeptReason;
pub use ran::Ran;
mod skipped;
#[cfg(test)]
mod full_set_tests;
#[cfg(test)]
mod json_tests;
#[cfg(test)]
mod text_tests;
pub mod finish;
use cjin_cases::{TestCase, ToolFault};

/// What the observations of a test's matching registrations say: `pass`, `fail`, `error` or `disputed`, and the
/// newest observation's id (the result id).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub outcome: String,
    pub result_id: String,
    /// Output from a matching failure, including any captured child traceback.
    pub message: String,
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
    pub last_results: std::collections::BTreeMap<String, String>,
    pub size: Option<String>,
    pub default_base: Option<String>,
    pub check_deadline: Option<CheckDeadline>,
    pub faults: Vec<ToolFault>,
    pub slower_paths: Vec<SlowerPath>,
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
    pub not_kept: std::collections::BTreeMap<String, NotKept>,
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
                if r.why_error.is_empty() { String::new() } else { format!(" ({})", r.why_error) }
            ));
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
        lines.extend(self.pending.iter().map(|(case, why)| format!("not run {} ({})", case.id, why.join(", "))));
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
        lines.extend(self.default_base.iter().cloned());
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
