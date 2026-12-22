use cjin_store::{ReadOnlyRefusal, Unusable};
use crate::Latch;

pub(super) fn mark(latch: &Latch, call: &str, error: String) {
    if ReadOnlyRefusal::of(&error).is_some() {
        latch.refused.get_or_init(|| error);
        return;
    }
    latch.unusable.get_or_init(|| Unusable::of(&error).unwrap_or_else(|| Unusable::new(format!("{call}: {error}"))).to_string());
}

#[cfg(test)]
#[path = "mark_tests.rs"]
mod tests;
