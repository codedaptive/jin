use std::collections::HashMap;

use crate::text::RunLog;
use crate::{TestEntry, TestOutcome};

/// One entry per pytest node id (`test_a.py::test_x[2-3]`) in a pytest run's log, read in one pass line by line
/// without colour, in the order each is first seen; each `@pytest.mark.parametrize` row has a node id of its own,
/// so it is its own entry. Two kinds of
/// line name a test: `-v`'s per-test line `<node id> <STATUS>[ (reason)]   [ NN%]`, and the short summary's `<STATUS>
/// <node id>[ - <message>]`; pytest-xdist's `[gwN] [ NN%] ` before either is passed over. PASSED and XPASS (an xfail
/// test whose assertions held; a strict one prints FAILED) are passed, FAILED and ERROR (a test's setup or teardown
/// raised) failed, SKIPPED and XFAIL skipped: an expected failure shows nothing passing, and pytest's junitxml files it
/// as skipped. A node id named again is the same entry: a later failure (a teardown ERROR after PASSED) makes it
/// failed, and a summary's message becomes a failed entry's message. A line with no node id (`SKIPPED [1] test_a.py:5:
/// no`, a collection error `ERROR test_b.py`) is not an entry. `-rA` names passed and xfailed tests by node id but a
/// skipped test only by its file and line; without `-v` or `-rA` pytest names only its failures and errors, so only
/// those are entries. pytest-rerunfailures' `RERUN` (a `-v` line, or a `-rR`/`-rA` summary line) is a failed try the
/// plugin ran again: a test whose tries end `PASSED`, or that no later line fails, is passed and flaky, with no place
/// or message, since the plugin prints none for a try it reran; one whose last try ends `FAILED` or `ERROR` is failed,
/// its message the failure's. The runner adds `-v` to a run that starts pytest, itself or through a Python launcher,
/// and sets its level to `-v`'s, leaving a run whose words already reach that level, or set it with `--verbosity`, as
/// written (`report_command`), so a check written plainly is read from its `-v` lines.
pub fn read_tests(log: &RunLog<'_>) -> Vec<TestEntry> {
    let mut entries: Vec<TestEntry> = Vec::new();
    // Per entry: whether every line read for it so far is a `RERUN`, so its last try is still to come.
    let mut reran: Vec<bool> = Vec::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    for line in log.plain_lines() {
        let line = without_worker(line.trim());
        let Some((name, status, message)) = summary_line(line).or_else(|| verbose_line(line)) else { continue };
        let message = message.map(str::to_string);
        let Some(&index) = seen.get(name) else {
            let (outcome, rerun) = match status {
                Status::Ended(outcome) => (outcome, false),
                Status::Rerun => (TestOutcome::Failed, true),
            };
            let message = message.filter(|_| !rerun && outcome == TestOutcome::Failed);
            seen.insert(name.to_string(), entries.len());
            entries.push(TestEntry { message, ..TestEntry::new(name, outcome) });
            reran.push(rerun);
            continue;
        };
        later_line(&mut entries[index], &mut reran[index], status, message);
    }
    for (entry, rerun) in entries.iter_mut().zip(reran) {
        if rerun {
            entry.outcome = TestOutcome::Passed;
            entry.flaky = true;
        }
    }
    entries
}

/// Folds a later line for a test into its entry, `reran` saying whether every earlier line for it was a `RERUN`. A
/// `RERUN` changes nothing. A failure makes the entry failed and not flaky, its message the line's (a teardown `ERROR`
/// after `PASSED`, or a last try that failed). A pass after only `RERUN` lines makes it passed and flaky; a skip after
/// them makes it skipped. Any other pass or skip leaves it as it is.
fn later_line(entry: &mut TestEntry, reran: &mut bool, status: Status, message: Option<String>) {
    match status {
        Status::Rerun => {}
        Status::Ended(TestOutcome::Failed) => {
            if message.is_some() {
                entry.message = message;
            }
            entry.outcome = TestOutcome::Failed;
            entry.flaky = false;
            *reran = false;
        }
        Status::Ended(outcome) if *reran => {
            entry.outcome = outcome;
            entry.flaky = outcome == TestOutcome::Passed;
            *reran = false;
        }
        Status::Ended(_) => {}
    }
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

/// A short-summary line, `FAILED test_a.py::test_x[2-3] - assert 2 == 3`: its node id, status and message.
fn summary_line(line: &str) -> Option<(&str, Status, Option<&str>)> {
    let (word, rest) = line.split_once(' ')?;
    let status = status(word)?;
    let (name, message) = match rest.split_once(" - ") {
        Some((name, message)) => (name, Some(message)),
        None => (rest.trim_end(), None),
    };
    is_node_id(name).then_some((name, status, message))
}

/// A `-v` per-test line, `test_a.py::test_s SKIPPED (no)   [100%]`: its node id and status. The status is the
/// first word after the `::` that is one; a row id may hold spaces (`test_x[a b]`), so it is not the first space.
fn verbose_line(line: &str) -> Option<(&str, Status, Option<&str>)> {
    let start = line.find("::")?;
    line[start..].match_indices(' ').find_map(|(offset, _)| {
        let name = &line[..start + offset];
        let word = line[start + offset + 1..].split(' ').next()?;
        let status = status(word)?;
        is_node_id(name).then_some((name, status, None))
    })
}

/// A node id: a path with no space, then `::` and the test's name.
fn is_node_id(name: &str) -> bool {
    name.split_once("::").is_some_and(|(path, test)| {
        !path.is_empty() && !path.contains(char::is_whitespace) && !test.is_empty()
    })
}

/// What one status word says of a test: how a try ended, or pytest-rerunfailures' `RERUN`, a failed try it ran again.
enum Status {
    Ended(TestOutcome),
    Rerun,
}

/// The status a pytest status word stands for.
fn status(word: &str) -> Option<Status> {
    match word {
        "PASSED" | "XPASS" => Some(Status::Ended(TestOutcome::Passed)),
        "FAILED" | "ERROR" => Some(Status::Ended(TestOutcome::Failed)),
        "SKIPPED" | "XFAIL" => Some(Status::Ended(TestOutcome::Skipped)),
        "RERUN" => Some(Status::Rerun),
        _ => None,
    }
}
