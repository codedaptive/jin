#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadOnlyRefusal {
    pub call: String,
}

impl ReadOnlyRefusal {
    pub const TAG: &'static str = "store opened read-only, write refused: ";

    pub fn new(call: impl Into<String>) -> ReadOnlyRefusal {
        ReadOnlyRefusal { call: call.into() }
    }

    pub fn of(error: &str) -> Option<ReadOnlyRefusal> {
        error.split_once(Self::TAG).map(|(_, call)| Self::new(call))
    }
}

#[cfg(test)]
#[path = "read_only_refusal_tests.rs"]
mod tests;
