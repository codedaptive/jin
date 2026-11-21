//! How a cover error prints: its message as it is.

use std::fmt;

use crate::CoverError;

impl fmt::Display for CoverError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}
