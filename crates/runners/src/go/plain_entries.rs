use super::failure_detail::failure_detail;
use crate::{TestEntry, TestOutcome};

/// One entry per line of a plain `go test` transcript which, trimmed, is `--- PASS: <name> (<secs>)`,
/// `--- FAIL: ...` or `--- SKIP: ...`, in order, named `<name>`. Without `-v` only failed tests print such a line,
/// so a passed or skipped test has no entry; the runner adds `-v` to a `go test` run that asks for no per-test
/// lines (`report_command`), so a plainly written check prints one for every test. A failed entry's place and
/// message are the first `failure_detail` found in:
/// 1. the lines after its `--- FAIL:` line indented deeper than it, where output without `-v` puts them (a
///    parent's deeper lines hold its subtests' blocks, so a parent shows its first failed subtest's detail);
/// 2. the lines between the last `=== RUN`, `=== NAME` or `=== CONT` line for its name and its `--- FAIL:` line,
///    where `-v` puts them;
/// 3. the line right after its `--- FAIL:` line, only when it starts `panic: ` at the left margin: a panic ends the
///    test binary, and go prints it there. Any other line there belongs to another test, so it gives nothing.
pub(crate) fn plain_entries(text: &str) -> Vec<TestEntry> {
    let lines: Vec<&str> = text.lines().collect();
    lines
        .iter()
        .enumerate()
        .filter_map(|(index, line)| {
            let (name, outcome) = result_line(line)?;
            let mut entry = TestEntry::new(name, outcome);
            if outcome == TestOutcome::Failed {
                (entry.place, entry.message) = detail(&lines, index, name);
            }
            Some(entry)
        })
        .collect()
}

/// The name and outcome of a `--- PASS|FAIL|SKIP: <name> (<secs>)` line.
fn result_line(line: &str) -> Option<(&str, TestOutcome)> {
    let rest = line.trim().strip_prefix("--- ")?;
    let (word, rest) = rest.split_once(": ")?;
    let outcome = match word {
        "PASS" => TestOutcome::Passed,
        "FAIL" => TestOutcome::Failed,
        "SKIP" => TestOutcome::Skipped,
        _ => return None,
    };
    let (name, secs) = rest.rsplit_once(" (")?;
    secs.ends_with(')').then_some((name, outcome))
}

/// The detail of the failed test `name` whose `--- FAIL:` line is `lines[index]`, by the three places in turn.
fn detail(lines: &[&str], index: usize, name: &str) -> (Option<String>, Option<String>) {
    let depth = indent(lines[index]);
    let after = &lines[index + 1..];
    let deeper: Vec<&str> = after.iter().take_while(|line| indent(line) > depth).copied().collect();
    let found = failure_detail(&deeper);
    if found != (None, None) {
        return found;
    }
    if let Some(start) = lines[..index].iter().rposition(|line| opens(line, name)) {
        let found = failure_detail(&lines[start + 1..index]);
        if found != (None, None) {
            return found;
        }
    }
    let panic = after.first().and_then(|line| line.strip_prefix("panic: "));
    (None, panic.map(|message| message.trim_end().to_string()))
}

/// Leading whitespace of a line; an empty line counts none, so it ends a block of deeper lines.
fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// Whether the line is `=== RUN`, `=== NAME` or `=== CONT` for the test `name`.
fn opens(line: &str, name: &str) -> bool {
    let line = line.trim();
    ["=== RUN", "=== NAME", "=== CONT"].iter().any(|frame| line.strip_prefix(frame).is_some_and(|rest| rest.trim() == name))
}
