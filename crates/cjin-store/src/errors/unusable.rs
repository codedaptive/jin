use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unusable {
    pub reason: String,
}

impl Unusable {
    pub const PRUNE_RUNNING: &'static str = "a prune is running";
    pub const TAG: &'static str = "store unusable for this call: ";

    pub fn new(reason: impl Into<String>) -> Unusable {
        Unusable { reason: reason.into() }
    }

    pub fn of(error: &str) -> Option<Unusable> {
        error.split_once(Self::TAG).map(|(_, reason)| Self::new(reason))
    }
}

impl fmt::Display for Unusable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", Self::TAG, self.reason)
    }
}

impl std::error::Error for Unusable {}

impl From<Unusable> for String {
    fn from(error: Unusable) -> String {
        error.to_string()
    }
}

#[cfg(test)]
#[path = "unusable_tests.rs"]
mod tests;
