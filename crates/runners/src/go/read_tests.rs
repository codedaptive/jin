use super::go_event::GoEvent;
use super::json_entries::json_entries;
use super::parse_event::parse_event;
use super::plain_entries::plain_entries;
use super::transcript::transcript;
use crate::TestEntry;

/// One entry per test from `go test` output. When any line is a `go test -json` event, the events are read
/// (`json_entries`): every test that ended has one. Otherwise the output is plain `go test`, read from
/// its transcript (`plain_entries`): with `-v` every test prints a `--- PASS|FAIL|SKIP:` line; without `-v` only
/// failed tests print one, so such output's passed and skipped tests give no entries. The runner adds `-v` to a
/// `go test` run that asks for no per-test lines (`report_command`), so a plainly written check is read from `-v`
/// lines.
pub(crate) fn read_tests(output: &str) -> Vec<TestEntry> {
    let events: Vec<GoEvent> = output.lines().filter_map(parse_event).collect();
    if events.is_empty() {
        plain_entries(&transcript(output))
    } else {
        json_entries(&events)
    }
}
