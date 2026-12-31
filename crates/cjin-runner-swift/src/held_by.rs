use cjin_cases::path_within;

pub(crate) fn held_by(holders: &[String], file: &str) -> bool {
    holders.iter().any(|holder| path_within(holder, file))
}

#[cfg(test)]
#[path = "held_by_tests.rs"]
mod tests;
