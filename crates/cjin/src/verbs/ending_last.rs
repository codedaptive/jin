pub(super) fn ending_last<'a>(failed: &'a [String], ending: &'a String) -> Vec<&'a String> {
    failed.iter().filter(|source| *source != ending).chain([ending]).collect()
}
