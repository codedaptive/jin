pub(crate) fn unlisted_at_bound(sources: &[String]) -> String {
    let (roots, next) = if sources.len() == 1 {
        ("root was", "it is")
    } else {
        ("roots were", "they are")
    };
    format!(
        "listing was stopped at the bound --within gave this invocation before {} {roots} listed: {}; {next} listed on the next call.",
        sources.len(), sources.join(", ")
    )
}

#[cfg(test)]
#[path = "unlisted_at_bound_tests.rs"]
mod tests;
