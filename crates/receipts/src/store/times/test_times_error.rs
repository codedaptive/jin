use std::{fmt, io};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TestTimesError {
    NotSettled,
    NotAReceiptId(String),
    Io(String),
}

impl fmt::Display for TestTimesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotSettled => {
                write!(f, "the top jin.toml has a problem, so where receipts are kept is not settled: nothing is written")
            }
            Self::NotAReceiptId(id) => write!(f, "{id} is not a receipt id"),
            Self::Io(error) => write!(f, "cannot write test times: {error}"),
        }
    }
}

impl std::error::Error for TestTimesError {}

impl From<io::Error> for TestTimesError {
    fn from(error: io::Error) -> Self {
        Self::Io(error.to_string())
    }
}
