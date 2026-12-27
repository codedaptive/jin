use std::collections::BTreeSet;

pub(crate) fn dependent_tests(readers: impl IntoIterator<Item = String>, mut held: BTreeSet<String>) -> BTreeSet<String> {
    held.extend(readers);
    held
}
