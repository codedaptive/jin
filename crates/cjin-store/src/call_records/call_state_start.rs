use crate::{CallStart, CallState};

impl CallState {
    pub fn start(&self) -> Option<&CallStart> {
        match self {
            Self::Untagged => None,
            Self::Tagged(start) | Self::Open(start, _) | Self::AgedOut(start, _) => Some(start),
        }
    }
}

#[cfg(test)]
#[path = "call_state_start_tests.rs"]
mod tests;
