use crate::read_file::read_receipts::read_receipts;
use crate::{CheckIndex, Receipts};

impl CheckIndex<'_> {
    pub fn receipts(&self) -> Receipts {
        let Some(i) = self.files.iter().position(|file| file.path == "jin.toml") else {
            return Receipts::Shared;
        };
        match &self.parsed(i).root {
            Ok(root) => read_receipts(&self.files[i], root).unwrap_or_default(),
            Err(_) => Receipts::Shared,
        }
    }
}

#[cfg(test)]
#[path = "check_index_receipts_tests.rs"]
mod check_index_receipts_tests;
