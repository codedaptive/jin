use crate::{classify_outcome, test_kind, RunnerKinds, StoredOutcome, StoredResult, SKIPPED};

pub(crate) struct GroupStatus {
    pub(crate) counts_for_retention: bool,
    pub(crate) has_result: bool,
    pub(crate) fails: bool,
    pub(crate) disputed: bool,
}

impl GroupStatus {
    pub(crate) fn of<E>(
        kinds: &RunnerKinds,
        name: &str,
        rows: &[(&StoredResult, bool)],
        output: &impl Fn(i64) -> Result<Result<Option<String>, String>, E>,
    ) -> Result<Self, E> {
        let mut pass = false;
        let mut other = false;
        let mut unreadable = false;
        let mut counts_for_retention = false;
        for (r, older) in rows {
            if r.forgotten {
                continue;
            }
            match r.outcome.as_str() {
                SKIPPED => continue,
                "pass" => pass = true,
                _ => match output(r.serial)? {
                    Err(_) => unreadable = true,
                    Ok(text) => {
                        let kind = test_kind(kinds, name);
                        if classify_outcome(kind, r.outcome.clone(), name, || Ok::<_, E>(text))? == StoredOutcome::Skip {
                            continue;
                        }
                        other = true;
                    }
                },
            }
            counts_for_retention |= !older;
        }
        let fails = other || unreadable;
        Ok(Self {
            counts_for_retention,
            has_result: pass || fails,
            fails,
            disputed: pass && other,
        })
    }
}

#[cfg(test)]
#[path = "group_status_tests.rs"]
mod tests;
