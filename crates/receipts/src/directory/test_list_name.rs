/// The file name of the list of test names that hashes to `hash`: `tests-<hash>.txt` (spec s7).
pub(crate) fn test_list_name(hash: &str) -> String {
    format!("tests-{hash}.txt")
}
