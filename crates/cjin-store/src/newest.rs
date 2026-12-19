#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Newest {
    Usable(String),
    Unusable,
}

#[cfg(test)]
#[path = "newest_tests.rs"]
mod tests;
