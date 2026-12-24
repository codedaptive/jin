use super::StoreCall;
use cjin_store::{OpenError, Store};

impl StoreCall {
    pub(crate) fn opened<D: Store>(&self, opened: &Result<D, OpenError>) {
        let set_aside = match opened {
            Ok(db) => db.set_aside(),
            Err(e) => e.set_aside().cloned(),
        };
        if let Some(set_aside) = set_aside {
            self.found_set_aside(&set_aside);
        }
    }
}

#[cfg(test)]
#[path = "opened_tests.rs"]
mod tests;
