use super::Database;
use cjin_store::Unusable;

impl Database {
    pub(super) fn failure(&self, call: &str, error: impl std::fmt::Display) -> String {
        self.3.get_or_init(|| {
            let why = error.to_string();
            Unusable::of(&why).unwrap_or_else(|| Unusable::new(format!(
                "{call}: {why}; the tests it would have answered run fresh"
            )))
        }).to_string()
    }
}
