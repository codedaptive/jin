use crate::cargo_status::cargo_status;
use crate::entry_status::entry_status;
use crate::region_statuses::region_statuses;
use crate::running::running;
use crate::summary_counts::summary_counts;
use crate::test_line::test_line;

pub(crate) fn join_glued(own: String, code: Option<i32>) -> String {
    let lines: Vec<_> = own.split('\n').collect();
    let closing = closing_summaries(&lines);
    if closing.is_empty() {
        return own;
    }
    let mut section = Vec::new();
    let mut output = String::new();
    for (index, line) in lines.iter().enumerate() {
        if closing.contains(&index) {
            append_section(&mut output, &section, &line["test result: ".len()..], code);
            section.clear();
            output.push_str(line);
            output.push('\n');
        } else {
            section.push(line);
        }
    }
    append(&mut output, &section);
    output.pop();
    output
}

fn closing_summaries(lines: &[&str]) -> Vec<usize> {
    let mut closing = Vec::new();
    let mut later = false;
    for (index, line) in lines.iter().enumerate().rev() {
        if running(line) {
            later = false;
        } else if line.starts_with("test result: ") {
            if !later {
                closing.push(index);
            }
            later = true;
        }
    }
    closing
}

fn append_section(output: &mut String, lines: &[&str], summary: &str, code: Option<i32>) {
    let mut passed = 0;
    let mut failed = 0;
    let mut joins = Vec::new();
    let visible = crate::mask_quoted_failure::mask_quoted_failure(lines);
    for (index, line) in visible.iter().enumerate() {
        let Some((name, tail)) = line.strip_prefix("test ").and_then(|s| s.split_once(" ... ")) else {
            continue;
        };
        let status = cargo_status(tail).or_else(|| {
            let (at, text) = single_status(tail, &visible, index)?;
            joins.push((index, at, name, text));
            cargo_status(text)
        });
        passed += usize::from(status == Some("pass"));
        failed += usize::from(status == Some("fail"));
    }
    let mut start = 0;
    if !stray(&visible, &joins) && summary_counts(code, summary, &visible, passed, failed) {
        for (test, status, name, value) in joins {
            append(output, &lines[start..test]);
            output.push_str(&format!("test {name} ... {value}\n"));
            if test < status {
                append(output, &lines[test + 1..status]);
            }
            start = status + 1;
        }
    }
    append(output, &lines[start..]);
}

fn stray(lines: &[&str], joins: &[(usize, usize, &str, &str)]) -> bool {
    let mut joins = joins.iter().peekable();
    lines.iter().enumerate().filter(|(_, line)| test_line(line)).any(|(test, _)| {
        let status = joins.next_if(|join| join.0 == test).map(|join| join.1);
        region_statuses(lines, test).any(|(at, _)| Some(at) != status)
    })
}

fn append(output: &mut String, lines: &[&str]) {
    for line in lines {
        output.push_str(line);
        output.push('\n');
    }
}

fn single_status<'a>(tail: &'a str, lines: &[&'a str], test: usize) -> Option<(usize, &'a str)> {
    let mut candidates = entry_status(tail).map(|kind| (test, kind)).into_iter()
        .chain(region_statuses(lines, test));
    let (at, kind) = candidates.next()?;
    if candidates.next().is_some() {
        return None;
    }
    match kind {
        "pass" => Some((at, "ok")),
        "fail" => Some((at, "FAILED")),
        "skipped" => Some((at, if at == test { tail } else { lines[at] }.trim())),
        _ => None,
    }
}

#[cfg(test)]
#[path = "join_glued_tests.rs"]
mod tests;
