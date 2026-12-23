pub(crate) fn unusable_reason(error: &str) -> String {
    match cjin_store::Unusable::of(error) {
        Some(unusable) => unusable.reason,
        None => error.strip_prefix("4:").unwrap_or(error).to_owned(),
    }
}

#[cfg(test)]
#[path = "unusable_reason_tests.rs"]
mod tests;
