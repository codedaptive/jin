use cjin_store::{counted, Counted, Observation};

pub(crate) fn passed(
    seen: Option<&Vec<Observation>>,
    output: &dyn Fn(&str) -> Result<Option<String>, String>,
) -> Result<bool, String> {
    Ok(match counted(seen.into_iter().flatten(), output)? {
        Counted::Kept(results) => !results.is_empty() && results.iter().all(|result| result.outcome == "pass"),
        Counted::Missing(_) => false,
    })
}
