//! `missing_for`: the tests of the check's last list that this run did not run (spec s9).

use crate::TestEntry;

/// The names on `last` with no entry in `entries`, sorted (`receipts::missing_tests`). Empty when there is no
/// last list, when `narrowed` (the run ran only named tests, `narrows`; the others were not asked for), or when the
/// run did not exit with its reader's outcome (`exited_and_read`: proven, flaky, failed or no tests, and not a
/// `command` check whose tests went uncounted), since then its entries are not the whole of what ran. A run asked for
/// names that could not narrow ran whole, so its missing tests are reported. A fact beside the outcome: it never
/// changes it (spec s9).
pub(crate) fn missing_for(
    last: Option<&[String]>,
    narrowed: bool,
    exited_and_read: bool,
    entries: &[TestEntry],
) -> Vec<String> {
    match last {
        Some(last) if !narrowed && exited_and_read => {
            let now: Vec<String> = entries.iter().map(|entry| entry.name.clone()).collect();
            receipts::missing_tests(last, &now)
        }
        _ => Vec::new(),
    }
}
