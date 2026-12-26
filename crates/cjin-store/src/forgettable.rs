use crate::{classify_outcome, Observation, StoredOutcome};

pub fn forgettable<'a, E>(
    kept: &[&'a Observation],
    output: impl Fn(&Observation) -> Result<Option<String>, E>,
) -> Result<Vec<&'a Observation>, E> {
    let mut results = Vec::new();
    for &record in kept {
        if classify_outcome(record.outcome.clone(), || output(record))? != StoredOutcome::Skip {
            results.push(record);
        }
    }
    let disputed = results.iter().any(|r| r.outcome == "pass") && results.iter().any(|r| r.outcome != "pass");
    results.retain(|r| disputed || r.outcome == "error");
    Ok(results)
}

#[cfg(test)]
#[path = "forgettable_tests.rs"]
mod tests;
