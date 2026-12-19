use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum ProducerError {
    DepInfoGone(String),
    Other(String),
}

impl From<String> for ProducerError {
    fn from(reason: String) -> Self {
        Self::Other(reason)
    }
}

impl fmt::Display for ProducerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DepInfoGone(reason) | Self::Other(reason) => f.write_str(reason),
        }
    }
}

#[cfg(test)]
#[path = "producer_error_tests.rs"]
mod tests;
