use super::Database;
use cjin_store::{ReadOnlyRefusal, Unusable};

impl Database {
    pub(super) fn failure(&self, call: &str, error: impl std::fmt::Display) -> String {
        let why = error.to_string();
        if let Some(refusal) = ReadOnlyRefusal::of(&why) {
            return refusal.to_string();
        }
        let fault = Unusable::of(&why).unwrap_or_else(|| Unusable::new(format!(
            "{call}: {why}"
        )));
        if self.3.held().as_ref() == Some(&fault) {
            return fault.to_string();
        }
        self.3.mark(fault).to_string()
    }
}
