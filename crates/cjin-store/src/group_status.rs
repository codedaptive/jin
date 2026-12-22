use crate::{classify_outcome, StoredOutcome, StoredResult, SKIPPED};

pub(crate) struct GroupStatus {
    pub(crate) counts_for_retention: bool,
    pub(crate) has_result: bool,
    pub(crate) fails: bool,
    pub(crate) disputed: bool,
}

impl GroupStatus {
    pub(crate) fn of<E>(
        rows: &[(&StoredResult, bool)],
        output: &impl Fn(&str) -> Result<Result<Option<String>, String>, E>,
    ) -> Result<Self, E> {
        let mut pass = false;
        let mut other = false;
        let mut unreadable = false;
        let mut counts_for_retention = false;
        for (r, older) in rows {
            match r.outcome.as_str() {
                SKIPPED => continue,
                "pass" => pass |= !r.forgotten,
                _ if r.forgotten && *older => continue,
                _ => match output(&r.id)? {
                    Err(_) => unreadable |= !r.forgotten,
                    Ok(text) => {
                        if classify_outcome(r.outcome.clone(), || Ok::<_, E>(text))? == StoredOutcome::Skip {
                            continue;
                        }
                        other |= !r.forgotten;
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
