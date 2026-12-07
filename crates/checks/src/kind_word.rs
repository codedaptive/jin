//! The word for a check's kind (spec s4 `kind`).

use crate::Kind;

/// The word for a kind as the check file writes it (spec s4 `kind`) and as the definition's `kind` line carries it.
pub fn kind_word(kind: Kind) -> &'static str {
    match kind {
        Kind::Test => "test",
        Kind::Command => "command",
        Kind::Drive => "drive",
        Kind::Measure => "measure",
        Kind::Model => "model",
    }
}

#[cfg(test)]
#[path = "kind_word_tests.rs"]
mod kind_word_tests;
