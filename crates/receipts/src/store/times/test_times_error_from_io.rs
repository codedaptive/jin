use std::io;

use super::TestTimesError;

impl From<io::Error> for TestTimesError {
    fn from(error: io::Error) -> Self {
        Self::Io(error.to_string())
    }
}
