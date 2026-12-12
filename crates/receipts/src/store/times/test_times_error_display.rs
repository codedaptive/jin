use std::fmt;

use super::TestTimesError;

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
