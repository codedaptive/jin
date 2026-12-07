//! How a problem prints: `file:line:col  what  fix`, two spaces between the parts.

use std::fmt;

use crate::Problem;

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}:{}  {}  {}", self.file, self.line, self.col, self.what, self.fix)
    }
}

#[cfg(test)]
#[path = "problem_display_tests.rs"]
mod problem_display_tests;
