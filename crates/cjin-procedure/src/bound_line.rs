use crate::is_ting_wait_line::is_ting_wait_line;
use cjin_report::{BoundLeft, Report, ENDING_STARTS};

pub(crate) fn bound_line(reason: &str, launched: usize, says_none_started: bool, report: &Report) -> String {
    let BoundLeft { roots, tests } = &report.bound_left;
    let mut parts: Vec<String> = Vec::new();
    if report.bound_left_unknown {
        parts.push("how many tests are left is not yet known".to_owned());
    }
    if !tests.is_empty() {
        parts.push(format!("tests left: {} ({})", tests.join(", "), tests.len()));
    }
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
