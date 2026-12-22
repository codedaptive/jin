use crate::cargo_status::cargo_status;
use crate::header::header;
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
    for (index, line) in lines.iter().enumerate() {
        let Some((name, tail)) = line.strip_prefix("test ").and_then(|s| s.split_once(" ... ")) else {
            continue;
        };
        let status = cargo_status(tail).or_else(|| {
            let (offset, text) = single_status(&lines[index + 1..])?;
            let status_index = index + 1 + offset;
            let clean = tail.is_empty() && lines[index + 1..].iter().enumerate().take_while(|(_, line)| !stop(line))
                .all(|(at, line)| index + 1 + at == status_index || line.trim().is_empty());
            joins.push((index, status_index, name, text, clean));
            cargo_status(text)
        });
        passed += usize::from(status == Some("pass"));
        failed += usize::from(status == Some("fail"));
    }
    let unclean = joins.iter().filter(|join| !join.4).count();
    let mut start = 0;
    if !stray(lines, &joins) && unclean <= 1 && summary_counts(code, summary, lines, passed, failed) {
        for (test, status, name, value, _) in joins {
            append(output, &lines[start..test]);
            output.push_str(&format!("test {name} ... {value}\n"));
            append(output, &lines[test + 1..status]);
            start = status + 1;
        }
    }
    append(output, &lines[start..]);
}

fn stray(lines: &[&str], joins: &[(usize, usize, &str, &str, bool)]) -> bool {
    lines.iter().enumerate().filter(|(_, line)| test_line(line)).any(|(test, _)| {
        region_statuses(lines, test).any(|(at, kind)| {
            !joins.iter().any(|join| join.1 == at) && joins.iter().any(|join| cargo_status(join.3) != Some(kind))
        })
    })
}

fn append(output: &mut String, lines: &[&str]) {
    for line in lines {
        output.push_str(line);
        output.push('\n');
    }
}

fn single_status<'a>(lines: &[&'a str]) -> Option<(usize, &'a str)> {
    let mut statuses = lines.iter().take_while(|line| !stop(line)).copied().enumerate()
        .filter(|(_, text)| cargo_status(text).is_some());
    let only = statuses.next()?;
    statuses.next().is_none().then_some(only)
}

fn stop(line: &str) -> bool {
    test_line(line)
        || header(line)
        || line == "failures:"
        || running(line)
}
