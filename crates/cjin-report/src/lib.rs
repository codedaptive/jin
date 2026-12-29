mod bound_left;
pub use bound_left::BoundLeft;
mod add_bound_left;
#[cfg(test)]
mod add_bound_left_tests;
mod bound_left_work;
#[cfg(test)]
mod bound_left_work_tests;
mod add_fault;
mod add_finding;
mod add_late_fault;
mod add_slower_path;
mod add_unread_line;
#[cfg(test)]
mod add_unread_line_tests;
mod faults_outrank;
mod is_late;
#[cfg(test)]
mod is_late_tests;
mod late_fault;
mod slower_path;
mod slower_reason;
mod slower_reason_tool;
mod slower_reason_word;
pub use late_fault::LateFault;
pub use slower_path::SlowerPath;
pub use slower_reason::SlowerReason;
#[cfg(test)]
mod add_fault_tests;
#[cfg(test)]
mod add_finding_tests;
#[cfg(test)]
mod add_late_fault_tests;
#[cfg(test)]
mod add_slower_path_tests;
#[cfg(test)]
mod faults_outrank_tests;
#[cfg(test)]
mod late_fault_tests;
#[cfg(test)]
mod slower_reason_tool_tests;
#[cfg(test)]
mod slower_reason_word_tests;
mod check_deadline;
mod feedback;
pub use feedback::Feedback;
pub use check_deadline::CheckDeadline;
use cjin_cases::bound_message;
mod json;
mod not_kept;
mod tail;
mod not_kept_reason;
mod ran;
mod ran_line;
mod answer_line;
#[cfg(test)]
mod answer_line_tests;
mod first_stop;
mod real_stop;
#[cfg(test)]
mod real_stop_tests;
mod failed;
#[cfg(test)]
mod failed_tests;
#[cfg(test)]
mod ran_line_tests;
#[cfg(test)]
mod first_stop_tests;
mod run_why;
mod why_lines;
mod set_aside_line;
#[cfg(test)]
mod set_aside_line_tests;
pub use set_aside_line::set_aside_line;
pub use not_kept::NotKept;
pub use not_kept_reason::NotKeptReason;
pub use ran::Ran;
mod stop_kind;
pub use stop_kind::StopKind;
mod stop_kind_is_ending;
#[cfg(test)]
mod stop_kind_is_ending_tests;
mod stop_kind_is_real;
#[cfg(test)]
mod stop_kind_is_real_tests;
mod skipped;
mod complete_ending;
#[cfg(test)]
mod complete_ending_tests;
mod saveable_work;
#[cfg(test)]
mod saveable_work_tests;
mod ending_faults;
#[cfg(test)]
mod ending_faults_tests;
mod ending_held;
#[cfg(test)]
mod ending_held_tests;
mod ending_line;
#[cfg(test)]
mod ending_line_tests;
mod ending_starts;
mod kept_clause;
#[cfg(test)]
mod kept_clause_tests;
mod kept_line;
#[cfg(test)]
mod kept_line_tests;
mod kept_lines;
#[cfg(test)]
mod kept_lines_tests;
mod repeat_said;
#[cfg(test)]
mod repeat_said_tests;
mod told_ending;
#[cfg(test)]
mod told_ending_tests;
mod told_stop_line;
#[cfg(test)]
mod told_stop_line_tests;
mod is_told_line;
#[cfg(test)]
mod is_told_line_tests;
pub use is_told_line::is_told_line;
mod dependents_ending;
#[cfg(test)]
mod dependents_ending_tests;
mod uncollected_line;
#[cfg(test)]
mod uncollected_line_tests;
pub use uncollected_line::uncollected_line;
mod unreadable_kind;
pub use unreadable_kind::UnreadableKind;
mod unreadable_line;
#[cfg(test)]
mod unreadable_line_tests;
mod shown_findings;
#[cfg(test)]
mod shown_findings_tests;
mod unkept_is_ending;
mod keep_first_unkept_line;
#[cfg(test)]
mod keep_first_unkept_line_tests;
mod work_stopped;
#[cfg(test)]
mod work_stopped_tests;
pub use unreadable_line::unreadable_line;
pub use ending_starts::ENDING_STARTS;
pub use kept_clause::kept_clause;
pub use kept_line::kept_line;
pub use kept_lines::kept_lines;
pub use repeat_said::repeat_said;
pub use told_stop_line::told_stop_line;
#[cfg(test)]
mod json_tests;
#[cfg(test)]
mod text_tests;
#[cfg(test)]
mod tail_tests;
pub mod finish;
#[cfg(test)]
mod finish_tests;
use cjin_cases::{TestCase, ToolFault};

mod answer;
mod reason_json;
mod reason_suffix;
pub use answer::Answer;
use reason_suffix::reason_suffix;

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
    pub late_faults: Vec<LateFault>,
    pub told: bool,
    pub stop_line: Option<String>,
    pub stop_kind: std::collections::BTreeSet<StopKind>,
    pub stop_kept: Option<bool>,
    pub receipt_written: Option<bool>,
    pub receipt_to_write: bool,
    pub saved_runs: usize,
    pub slower_paths: Vec<SlowerPath>,
    pub wide: Option<String>,
    pub refusal: Option<String>,
    pub findings: Vec<String>,
    pub feedback: Vec<Feedback>,
    pub receipts: Vec<String>,
    pub disputed_receipt: bool,
    pub unkept_line: Option<String>,
    pub held: usize,
    pub not_run: Vec<String>,
    pub planned: Vec<String>,
    pub plan: bool,
    pub total_unknown: bool,
    pub not_kept: std::collections::BTreeMap<String, NotKept>,
    pub set_aside: Option<(std::path::PathBuf, std::path::PathBuf)>,
    pub bound_left: BoundLeft,
    pub bound_left_unknown: bool,
    pub passed_over: bool,
}

fn result_id(id: &str) -> Option<&str> {
    (!id.is_empty()).then_some(id)
}

impl Report {
    pub fn text(&self) -> String {
        let mut lines: Vec<String> =
            self.size.iter().chain(self.size.as_ref().and(self.default_base.as_ref())).cloned().collect();
        let skipped = self.skipped();
        for r in self.ran.iter().filter(|r| r.outcome != "skipped") {
            lines.push(r.line());
            lines.extend(why_lines::why_lines(r).iter().flat_map(|why| why.lines()).map(|l| format!("    {l}")));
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
        lines.extend(self.pending.iter().map(|(case, why)| {
            format!("not run {} ({})", case.id, cjin_cases::shown_reasons(why).join(", "))
        }));
        for (name, path) in &self.left_out {
            let last = self.last_results.get(name).map_or_else(String::new, |result| format!("; last result: {result}"));
            lines.push(format!("left out {name}: this folder does not hold {path}{last}"));
        }
        lines.extend(self.not_run.iter().map(|line| format!("not run: {line}")));
        lines.extend(self.set_aside.iter().map(|(old, new)| set_aside_line(old, new)));
        if let Some(refusal) = &self.refusal {
            lines.push(format!("refused: {refusal}"));
        }
        lines.extend(self.shown_findings().map(|f| format!("finding: {f}")));
        lines.extend(self.feedback.iter().map(|f| f.text()));
        lines.extend(self.check_deadline.iter().map(CheckDeadline::line));
        lines.extend(self.tail(self.summary(skipped.len())));
        lines.join("\n")
    }

    fn summary(&self, skipped: usize) -> String {
        let wide = self.wide.as_ref().map_or_else(String::new, |wide| format!("{wide}. "));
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
