use std::io;

use super::PublishError;

impl From<io::Error> for PublishError {
    fn from(error: io::Error) -> Self {
        PublishError::Io(error.to_string())
    }
}
