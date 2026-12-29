use super::live_reads::live_reads;
use super::missing_newest::missing_newest;
use super::missing_unread::missing_unread;
use super::tests_for_missing::tests_for_missing;
use super::unread_reasons::unread_reasons;
use cjin_procedure::answer_of;
use cjin_rows::Reason;
use cjin_store::{counted, recorded_parts, timed_unread, Counted, RecordTime, Recorded, Registrations, StoredObservation};
use std::collections::{BTreeMap, BTreeSet, HashMap};

fn missing_answer(
    pairs: &[(String, String)],
    observation_of: impl Fn(&str) -> Result<Option<StoredObservation>, String>,
) -> Result<Option<(RecordTime, String, String, Option<Reason>)>, String> {
    let newest = timed_unread(pairs, observation_of)?.into_iter().map(|(time, ..)| time).max();
    Ok(Some((newest.unwrap_or(RecordTime::Unreadable), String::new(), "none".to_string(), None)))
}

#[allow(clippy::type_complexity)]
pub(super) fn test_answers<'k>(
    test: &str,
    keys: impl IntoIterator<Item = &'k str>,
    observations: &HashMap<(String, String), Vec<Recorded>>,
    output: impl Fn(&str) -> Result<Option<String>, String>,
    observation_of: impl Fn(&str) -> Result<Option<StoredObservation>, String>,
    registrations: impl FnOnce() -> Result<Registrations, String>,
) -> Result<BTreeMap<String, (Option<(RecordTime, String, String, Option<Reason>)>, String)>, String> {
    let regs = registrations()?;
    let keyless_pairs = regs.unread.get(test).map(Vec::as_slice).unwrap_or_default();
    let mut keys: BTreeSet<&str> = keys.into_iter().collect();
    keys.extend(observations.keys().filter(|(name, _)| name == test).map(|(_, key)| key.as_str()));
    keys.extend(regs.missing.get(test).into_iter().flatten().map(|(key, _)| key.as_str()));
    keys.extend((!keyless_pairs.is_empty()).then_some(""));
    let keyless = keys.take("");
    let keys: Vec<_> = keys.into_iter().chain(keyless).collect();
    let (mut newest, mut unread) = (Vec::new(), Vec::new());
    for key in &keys {
        let joined = if key.is_empty() { keyless_pairs } else { &[] };
        let parts = observations.get(&(test.to_owned(), key.to_string())).map(|records| {
            let (readable, damaged) = recorded_parts(records);
            (live_reads(records), readable, damaged)
        });
        let (latest, found) = match parts {
            Some((Some(live), readable, damaged)) => {
                let (latest, mut pairs) = match counted(test, live.iter().copied(), &output)? {
                    Counted::Kept { kept, unread } => {
                        let latest = kept.last().zip(answer_of(&kept))
                            .map(|(row, answer)| (row.time, answer.result_id, answer.outcome, answer.reason));
                        (latest, unread)
                    }
                    Counted::Skipped(skip) => (Some((skip.time, skip.id.clone(), "skipped".to_string(), None)), Vec::new()),
                    Counted::Missing(_) => {
                        let pairs = missing_unread(test, &damaged, &readable, &output)?;
                        (missing_answer(&pairs, &observation_of)?, pairs)
                    }
                };
                pairs.extend_from_slice(joined);
                let rows: Vec<_> = live.into_iter().cloned().collect();
                (latest, tests_for_missing(&regs, test, key, pairs, &rows, &output, &observation_of)?)
            }
            Some((None, readable, damaged)) => {
                let mut found = missing_newest(test, key, &damaged, &readable, &regs, &output, &observation_of)?;
                let latest = missing_answer(&found.0, &observation_of)?;
                found.0.extend_from_slice(joined);
                (latest, found)
            }
            None => {
                let mut found = tests_for_missing(&regs, test, key, Vec::new(), &[], &output, &observation_of)?;
                found.0.extend_from_slice(joined);
                (None, found)
            }
        };
        unread.push(found);
        newest.push(latest);
    }
    let reasons = unread_reasons(&unread, observation_of, cjin_procedure::distinct_reasons)?;
    Ok(keys.into_iter().map(str::to_owned).zip(newest.into_iter().zip(reasons)).collect())
}
