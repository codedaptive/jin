pub(crate) fn found_failure(result: &Result<(), String>) -> Option<&str> {
    result.as_ref().err()?.strip_prefix("1:")
}
