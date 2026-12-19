use cjin_runner::NAMES_PER_LIST;
use std::collections::BTreeSet;

pub(crate) fn libtest_args(names: &[&str], listed: Option<&[(String, bool)]>) -> Vec<String> {
    let exact = || names.iter().copied().chain(["--exact", "--include-ignored"]).map(String::from).collect();
    let Some(listed) = listed.filter(|_| names.len() > NAMES_PER_LIST) else {
        return exact();
    };
    let mut prefixes = BTreeSet::new();
    for name in names {
        let Some(at) = name.rfind("::") else {
            return exact();
        };
        prefixes.insert(&name[..at + 2]);
        if prefixes.len() > NAMES_PER_LIST {
            return exact();
        }
    }
    let selected: BTreeSet<_> = listed.iter().filter(|(_, ignored)| !ignored).map(|(name, _)| name.as_str())
        .filter(|name| prefixes.iter().any(|&prefix| name.contains(prefix)))
        .collect();
    if selected != names.iter().copied().collect() {
        return exact();
    }
    prefixes.into_iter().map(String::from).collect()
}

#[cfg(test)]
#[path = "libtest_args_tests.rs"]
mod tests;
