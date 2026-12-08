use super::json_entries::json_entries;
use super::parse_event::parse_event;
use super::plain_entries::plain_entries;
use super::transcript::transcript;
use crate::text::RunLog;
use crate::TestEntry;

/// One entry per test from a `go test` run's log. When any line is a `go test -json` event, the events are read
/// (`json_entries`): every test that ended has one. Otherwise the log is plain `go test`, read from
/// its transcript (`plain_entries`): with `-v` every test prints a `--- PASS|FAIL|SKIP:` line; without `-v` only
/// failed tests print one, so such a log's passed and skipped tests give no entries. The runner adds `-v` to a
/// `go test` run that asks for no per-test lines (`report_command`), so a plainly written check is read from `-v`
/// lines. Two passes over the log: one that stops at its first event, one to read the entries.
pub(crate) fn read_tests(log: &RunLog<'_>) -> Vec<TestEntry> {
    if log.lines().any(|line| parse_event(&line).is_some()) {
        json_entries(log.lines().filter_map(|line| parse_event(&line)))
    } else {
        plain_entries(transcript(log))
    }
}
