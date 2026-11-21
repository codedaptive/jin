//! render_plain: the plain-text answer of one verb (spec s5).
use super::{check_lines, problem_line, summary_line, Report};

/// The whole plain answer, every line ending "\n": the problem lines, each check's lines with ids padded to the
/// widest, then for a run with checks a blank line and the summary (as s5 shows it), and last `next: {next}`.
pub fn render_plain(r: &Report, next: &str) -> String {
    let id_width = r.checks.iter().map(|c| c.id.chars().count()).max().unwrap_or(0);
    let mut lines: Vec<String> = r.problems.iter().map(problem_line).collect();
    for c in &r.checks {
        lines.extend(check_lines(c, r.verb, id_width));
    }
    if r.verb == "run" && !r.checks.is_empty() {
        lines.push(String::new());
        lines.push(summary_line(&r.checks));
    }
    lines.push(format!("next: {next}"));
    lines.iter().map(|l| format!("{l}\n")).collect()
}
