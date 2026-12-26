use super::missing_newest::missing_newest;
use super::tests_for_missing::tests_for_missing;
use super::unread_reasons::unread_reasons;
use cjin_store::{counted, Counted, Observed, Registrations, StoredObservation};
use std::cell::LazyCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[allow(clippy::type_complexity)]
pub(super) fn test_answers<'k>(
    test: &str,
    keys: impl IntoIterator<Item = &'k str>,
    observations: &HashMap<(String, String), Observed>,
    output: impl Fn(&str) -> Result<Option<String>, String>,
    observation_of: impl Fn(&str) -> Result<Option<StoredObservation>, String>,
    registrations: impl FnOnce() -> Result<Registrations, String>,
) -> Result<BTreeMap<String, (Option<(String, String)>, String)>, String> {
    let mut keys: BTreeSet<_> = keys.into_iter().collect();
    let keyless = keys.take("");
    let keys: Vec<_> = keys.into_iter().chain(keyless).collect();
    let registrations = LazyCell::new(registrations);
    let regs = || registrations.as_ref().map_err(String::clone);
    let (mut newest, mut unread) = (Vec::new(), Vec::new());
    for key in &keys {
        let mut latest = None;
        unread.push(match observations.get(&(test.to_owned(), key.to_string())) {
            Some(Observed::Read(rows)) => match counted(rows, &output)? {
                Counted::Kept { kept, .. } => {
                    latest = kept.last().map(|row| (row.id.clone(), row.outcome.clone()));
                    Default::default()
                }
                Counted::Skipped(skip) => {
                    latest = Some((skip.id.clone(), "skipped".to_string()));
                    Default::default()
                }
                Counted::Missing(pairs) => tests_for_missing(regs()?, test, key, pairs, rows, &output, &observation_of)?,
            },
            Some(Observed::Missing(history)) => missing_newest(test, key, history, regs()?, &output, &observation_of)?,
            None => Default::default(),
        });
        newest.push(latest);
    }
    let reasons = unread_reasons(&unread, &observation_of)?;
    Ok(keys.into_iter().map(str::to_owned).zip(newest.into_iter().zip(reasons)).collect())
}
