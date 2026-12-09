//! How a cover error prints: its message as it is.

use std::fmt;

use crate::CoverError;

impl fmt::Display for CoverError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

#[cfg(test)]
#[path = "cover_error_display_tests.rs"]
mod cover_error_display_tests;
