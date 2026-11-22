use std::collections::HashMap;

use crate::text::strip_colour;
use crate::{TestEntry, TestOutcome};

/// One entry per pytest node id (`test_a.py::test_x[2-3]`) in pytest output, colour stripped first, in the order
/// each is first seen; each `@pytest.mark.parametrize` row has a node id of its own, so it is its own entry. Two
/// kinds of line name a test: `-v`'s per-test line `<node id> <STATUS>[ (reason)]   [ NN%]`, and the short summary's
/// `<STATUS> <node id>[ - <message>]`; pytest-xdist's `[gwN] [ NN%] ` before either is passed over. PASSED and
/// XPASS (an xfail test whose assertions held; a strict one prints FAILED) are passed, FAILED and ERROR (a test's
/// setup or teardown raised) failed, SKIPPED and XFAIL skipped: an expected failure shows nothing passing, and
/// pytest's junitxml files it as skipped. A node id named again is the same entry: a later failure (a teardown
/// ERROR after PASSED) makes it failed, and a summary's message becomes a failed entry's message. A line with no
/// node id (`SKIPPED [1] test_a.py:5: no`, a collection error `ERROR test_b.py`) is not an entry. `-rA` names
/// passed and xfailed tests by node id but a skipped test only by its file and line; without `-v` or `-rA` pytest
/// names only its failures and errors, so only those are entries. The runner adds `-v` to a run that starts pytest,
/// itself or through a Python launcher, and sets no verbosity (`report_command`), so a check written plainly is read
/// from its `-v` lines.
pub fn read_tests(output: &str) -> Vec<TestEntry> {
    let plain = strip_colour(output);
    let mut entries: Vec<TestEntry> = Vec::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    for line in plain.lines() {
        let line = without_worker(line.trim());
        let Some((name, outcome, message)) = summary_line(line).or_else(|| verbose_line(line)) else { continue };
        let index = *seen.entry(name.to_string()).or_insert_with(|| {
            entries.push(TestEntry::new(name, outcome));
            entries.len() - 1
        });
        let entry = &mut entries[index];
        if outcome == TestOutcome::Failed {
            entry.outcome = TestOutcome::Failed;
        }
        if entry.outcome == TestOutcome::Failed && message.is_some() {
            entry.message = message.map(str::to_string);
        }
    }
    entries
}

/// The line after pytest-xdist's `[gw0] [ 50%] ` (or `[gw0] `), or the line as it is.
fn without_worker(line: &str) -> &str {
    let Some(rest) = line.strip_prefix("[gw").and_then(|rest| rest.split_once("] ")).map(|(_, rest)| rest) else {
        return line;
    };
    match rest.strip_prefix('[').and_then(|after| after.split_once("%] ")) {
        Some((_, after)) => after.trim_start(),
        None => rest.trim_start(),
    }
}

/// A short-summary line, `FAILED test_a.py::test_x[2-3] - assert 2 == 3`: its node id, outcome and message.
fn summary_line(line: &str) -> Option<(&str, TestOutcome, Option<&str>)> {
    let (word, rest) = line.split_once(' ')?;
    let outcome = status_outcome(word)?;
    let (name, message) = match rest.split_once(" - ") {
        Some((name, message)) => (name, Some(message)),
        None => (rest.trim_end(), None),
    };
    is_node_id(name).then_some((name, outcome, message))
}

/// A `-v` per-test line, `test_a.py::test_s SKIPPED (no)   [100%]`: its node id and outcome. The status is the
/// first word after the `::` that is one; a row id may hold spaces (`test_x[a b]`), so it is not the first space.
fn verbose_line(line: &str) -> Option<(&str, TestOutcome, Option<&str>)> {
    let start = line.find("::")?;
    line[start..].match_indices(' ').find_map(|(offset, _)| {
        let name = &line[..start + offset];
        let word = line[start + offset + 1..].split(' ').next()?;
        let outcome = status_outcome(word)?;
        is_node_id(name).then_some((name, outcome, None))
    })
}

/// A node id: a path with no space, then `::` and the test's name.
fn is_node_id(name: &str) -> bool {
    name.split_once("::").is_some_and(|(path, test)| {
        !path.is_empty() && !path.contains(char::is_whitespace) && !test.is_empty()
    })
}

/// The outcome a pytest status word stands for.
fn status_outcome(word: &str) -> Option<TestOutcome> {
    match word {
        "PASSED" | "XPASS" => Some(TestOutcome::Passed),
        "FAILED" | "ERROR" => Some(TestOutcome::Failed),
        "SKIPPED" | "XFAIL" => Some(TestOutcome::Skipped),
        _ => None,
    }
}
