//! `missing_for`: the tests of the check's last list that this run did not run (spec s9).

use crate::TestEntry;

/// The names on `last` with no entry in `entries`, sorted (`receipts::missing_tests`). Empty when there is no
/// last list, when `names` narrowed the run to some tests (the others were not asked for), or when the run did not
/// exit with its reader's outcome (`exited_and_read`: proven, failed or no tests), since then its entries are not
/// the whole of what ran. A fact beside the outcome: it never changes it (spec s9).
pub(crate) fn missing_for(
    last: Option<&[String]>,
    names: &[String],
    exited_and_read: bool,
    entries: &[TestEntry],
) -> Vec<String> {
    match last {
        Some(last) if names.is_empty() && exited_and_read => {
            let now: Vec<String> = entries.iter().map(|entry| entry.name.clone()).collect();
            receipts::missing_tests(last, &now)
        }
        _ => Vec::new(),
    }
}
