use super::{check_lines, problem_line, summary_line, Report};

pub fn render_plain(r: &Report, next: &str) -> String {
    let id_width = r.checks.iter().map(|c| c.id.chars().count()).max().unwrap_or(0);
    let mut lines: Vec<String> = r.problems.iter().map(problem_line).collect();
    for c in &r.checks {
        lines.extend(check_lines(c, r.verb, id_width));
    }
    lines.extend(r.notes.iter().map(|note| format!("note: {note}")));
    if r.verb == "run" && !r.checks.is_empty() {
        lines.push(String::new());
        lines.push(summary_line(&r.checks));
    }
    lines.push(format!("next: {next}"));
    lines.iter().map(|l| format!("{l}\n")).collect()
}
