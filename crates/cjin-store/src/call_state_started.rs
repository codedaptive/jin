use crate::CallState;

impl CallState {
    pub fn started_ms(&self) -> Option<i64> {
        match self {
            Self::Untagged => None,
            Self::Tagged(start) | Self::Open(start, _) | Self::AgedOut(start, _) => Some(start.started_ms),
        }
    }
}

#[cfg(test)]
#[path = "call_state_started_tests.rs"]
mod tests;
