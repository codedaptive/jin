use cjin_rows::Reason;
use cjin_store::{reason_kept, RecordTime, SKIPPED};

pub(super) fn file_outcome<'a>(
    newest: impl IntoIterator<Item = &'a Option<(RecordTime, String, String, Option<Reason>)>>,
) -> Option<(String, String, Option<Reason>)> {
    let (skips, results): (Vec<_>, Vec<_>) = newest.into_iter().flatten().partition(|row| row.2 == SKIPPED);
    let skip = skips.into_iter().rev().max_by_key(|row| row.0);
    results.into_iter().rev()
        .filter(|row| row.2 != "pass" || skip.is_none_or(|skip| row.0 > skip.0))
        .max_by_key(|row| row.0)
        .or(skip)
        .map(|(_, id, outcome, reason)| (id.clone(), outcome.clone(), reason_kept(None, outcome, "", "", reason.as_ref()).filter(|_| outcome != "disputed").cloned()))
}
