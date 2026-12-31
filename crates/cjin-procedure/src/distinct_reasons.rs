use std::collections::HashSet;

pub fn distinct_reasons(groups: &[Vec<String>]) -> Vec<String> {
    let mut seen = HashSet::new();
    groups.iter().flatten().filter(|reason| seen.insert(*reason)).cloned().collect()
}

#[cfg(test)]
#[path = "distinct_reasons_tests.rs"]
mod tests;
