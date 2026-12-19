use std::collections::BTreeSet;

pub(crate) fn protected_note(cargo: Vec<String>, python: Vec<String>) -> Option<String> {
    let names: BTreeSet<String> = cargo.into_iter().chain(python).collect();
    cjin_runner::protected_untraced(names.iter().map(String::as_str))
}
