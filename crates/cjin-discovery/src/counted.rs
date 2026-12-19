use cjin_rows::skip;
use cjin_store::Observation;

pub fn counted<'a, E>(
    seen: impl IntoIterator<Item = &'a Observation>,
    output: impl Fn(&str) -> Result<Option<String>, E>,
) -> Result<Vec<&'a Observation>, E> {
    let mut results = Vec::new();
    for observation in seen {
        if skip(&observation.outcome, || output(&observation.id))? {
            continue;
        }
        results.push(observation);
    }
    Ok(results)
}

#[cfg(test)]
#[path = "counted_tests.rs"]
mod tests;
