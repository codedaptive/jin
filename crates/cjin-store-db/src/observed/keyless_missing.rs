use super::keyless::Groups;
use std::collections::HashSet;

pub(crate) fn keyless_missing<'a>(groups: &Groups<'a>) -> HashSet<&'a str> {
    groups.iter()
        .filter(|(_, (rows, lost))| !rows.is_empty() && !lost.is_empty())
        .map(|(&key, _)| key)
        .collect()
}

#[cfg(test)]
#[path = "keyless_missing_tests.rs"]
mod tests;
