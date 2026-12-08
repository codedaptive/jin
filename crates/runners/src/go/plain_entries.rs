use std::collections::HashMap;

use super::failure_detail::FailureDetail;
use super::indent::indent;
use super::pending_failure::PendingFailure;
use crate::{TestEntry, TestOutcome};

/// One entry per line of a plain `go test` transcript which, trimmed, is `--- PASS: <name> (<secs>)`,
/// `--- FAIL: ...` or `--- SKIP: ...`, in order, named `<name>`. Without `-v` only failed tests print such a line,
/// so a passed or skipped test has no entry; the runner adds `-v` to a `go test` run that asks for no per-test
/// lines (`report_command`), so a plainly written check prints one for every test. A failed entry's place and
/// message are the first `FailureDetail` found in:
/// 1. the lines after its `--- FAIL:` line indented deeper than it, where output without `-v` puts them (a
///    parent's deeper lines hold its subtests' blocks, so a parent shows its first failed subtest's detail);
/// 2. the lines between the last `=== RUN`, `=== NAME` or `=== CONT` line for its name and its `--- FAIL:` line,
///    where `-v` puts them; a result line for the name ends that span, so a later `--- FAIL:` line for the same
///    name with no new `=== ` line between finds nothing here;
/// 3. the line right after its `--- FAIL:` line, only when it starts `panic: ` at the left margin: a panic ends the
///    test binary, and go prints it there. Any other line there belongs to another test, so it gives nothing.
///
/// The lines are read once, in order: a failed entry waits (`PendingFailure`) until its deeper lines end, and
/// each name opened by a `=== ` line keeps only its `FailureDetail` until its result line.
pub(crate) fn plain_entries(lines: impl IntoIterator<Item = String>) -> Vec<TestEntry> {
    let mut entries = Vec::new();
    let mut pending: Vec<PendingFailure> = Vec::new();
    let mut opened: HashMap<String, FailureDetail> = HashMap::new();
    for line in lines {
        pending.retain_mut(|failure| !failure.read(Some(&line), &mut entries));
        opened.values_mut().for_each(|detail| detail.add(&line));
        if let Some(name) = opener(&line) {
            opened.insert(name.to_string(), FailureDetail::default());
        }
        let Some((name, outcome)) = result_line(&line) else { continue };
        let before = opened.remove(name).unwrap_or_default();
        entries.push(TestEntry::new(name, outcome));
        if outcome == TestOutcome::Failed {
            let (at, depth, deeper) = (entries.len() - 1, indent(&line), FailureDetail::default());
            pending.push(PendingFailure { at, depth, deeper, before, started: false });
        }
    }
    for mut failure in pending {
        failure.read(None, &mut entries);
    }
    entries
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

/// The test a `=== RUN`, `=== NAME` or `=== CONT` line names.
fn opener(line: &str) -> Option<&str> {
    let line = line.trim();
    ["=== RUN", "=== NAME", "=== CONT"].iter().find_map(|frame| line.strip_prefix(frame)).map(str::trim)
}
