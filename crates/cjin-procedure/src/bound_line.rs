use crate::is_ting_wait_line::is_ting_wait_line;
use cjin_report::{Report, ENDING_STARTS};

pub(crate) fn bound_line(reason: &str, roots: &[String], launched: usize, says_none_started: bool, report: &Report) -> String {
    let mut parts: Vec<String> = tests_left(report).into_iter().collect();
    if !roots.is_empty() {
        parts.push(format!("roots not listed: {}", roots.join(", ")));
    }
    if says_none_started && launched == 0 {
        parts.push("0 test runs started".to_owned());
    }
    let when = if launched == 0 { " before the first test could be launched" } else { "" };
    let named = if parts.is_empty() { String::new() } else { format!("; {}", parts.join("; ")) };
    let [_, bound] = ENDING_STARTS;
    let tail = if is_ting_wait_line(reason) { String::new() } else { format!(" {reason}") };
    format!("{bound}{when}{named}.{tail}")
}

fn tests_left(report: &Report) -> Option<String> {
    let mut left: Vec<&str> = Vec::new();
    for (case, _) in &report.pending {
        if !left.contains(&case.id.as_str()) {
            left.push(&case.id);
        }
    }
    (!left.is_empty()).then(|| format!("tests left: {} ({})", left.join(", "), left.len()))
}
