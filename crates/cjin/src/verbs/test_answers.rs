use super::missing_newest::missing_newest;
use super::tests_for_missing::tests_for_missing;
use super::unread_reasons::unread_reasons;
use cjin_procedure::answer_of;
use cjin_store::{counted, timed_unread, Counted, Observed, RecordTime, Registrations, StoredObservation};
use std::collections::{BTreeMap, BTreeSet, HashMap};

fn missing_answer(
    pairs: &[(String, String)],
    observation_of: impl Fn(&str) -> Result<Option<StoredObservation>, String>,
) -> Result<Option<(RecordTime, String, String)>, String> {
    let newest = timed_unread(pairs, observation_of)?.into_iter().map(|(time, ..)| time).max();
    Ok(Some((newest.unwrap_or(RecordTime::Unreadable), String::new(), "none".to_string())))
}

#[allow(clippy::type_complexity)]
pub(super) fn test_answers<'k>(
    test: &str,
    keys: impl IntoIterator<Item = &'k str>,
    observations: &HashMap<(String, String), Observed>,
    output: impl Fn(&str) -> Result<Option<String>, String>,
    observation_of: impl Fn(&str) -> Result<Option<StoredObservation>, String>,
    registrations: impl FnOnce() -> Result<Registrations, String>,
) -> Result<BTreeMap<String, (Option<(RecordTime, String, String)>, String)>, String> {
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
        let mut latest = None;
        let mut found = match observations.get(&(test.to_owned(), key.to_string())) {
            Some(Observed::Read(rows)) => match counted(rows, &output)? {
                Counted::Kept { kept, unread } => {
                    latest = kept.last().zip(answer_of(&kept))
                        .map(|(row, answer)| (row.time, answer.result_id, answer.outcome));
                    tests_for_missing(&regs, test, key, unread, rows, &output, &observation_of)?
                }
                Counted::Skipped(skip) => {
                    latest = Some((skip.time, skip.id.clone(), "skipped".to_string()));
                    tests_for_missing(&regs, test, key, Vec::new(), rows, &output, &observation_of)?
                }
                Counted::Missing(pairs) => {
                    latest = missing_answer(&pairs, &observation_of)?;
                    tests_for_missing(&regs, test, key, pairs, rows, &output, &observation_of)?
                }
            },
            Some(Observed::Missing(history)) => {
                let found = missing_newest(test, key, history, &regs, &output, &observation_of)?;
                latest = missing_answer(&found.0, &observation_of)?;
                found
            }
            None => tests_for_missing(&regs, test, key, Vec::new(), &[], &output, &observation_of)?,
        };
        if key.is_empty() {
            found.0.extend_from_slice(keyless_pairs);
        }
        unread.push(found);
        newest.push(latest);
    }
    let reasons = unread_reasons(&unread, &observation_of)?;
    Ok(keys.into_iter().map(str::to_owned).zip(newest.into_iter().zip(reasons)).collect())
}
