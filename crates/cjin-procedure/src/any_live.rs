use cjin_store::Recorded;

pub(crate) fn any_live(
    observed: Option<&[Recorded]>,
    output: impl Fn(&str) -> Result<Option<String>, String>,
) -> bool {
    observed.unwrap_or_default().iter().any(|record| match record {
        Recorded::Damaged(_) => true,
        Recorded::Read(read) => !matches!(output(&read.id), Ok(None)),
    })
}

#[cfg(test)]
#[path = "any_live_tests.rs"]
mod tests;
