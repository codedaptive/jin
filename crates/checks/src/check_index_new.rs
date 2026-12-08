//! Builds a check index over a caller's check files.

use std::cell::OnceCell;

use crate::{CheckFile, CheckIndex};

impl<'a> CheckIndex<'a> {
    /// The index of `files`, in the order given. Parses nothing: each file is parsed when an answer first needs it.
    pub fn new(files: &'a [CheckFile]) -> Self {
        CheckIndex { files, parsed: files.iter().map(|_| OnceCell::new()).collect() }
    }
}

#[cfg(test)]
#[path = "check_index_new_tests.rs"]
mod check_index_new_tests;
