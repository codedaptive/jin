pub(super) fn missed(id: &str, test: &str, reason: &str) -> String {
    format!("the record {id} of {test} is missing: {reason}.\n")
}
