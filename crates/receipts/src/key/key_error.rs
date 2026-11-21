use std::fmt;

/// Why a key could not be made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeyError {
    /// A part of the key that is empty or not hex, as given.
    NotHex(String),
}

impl fmt::Display for KeyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KeyError::NotHex(value) => write!(f, "a key part must be non-empty hex, got {value:?}"),
        }
    }
}

impl std::error::Error for KeyError {}
