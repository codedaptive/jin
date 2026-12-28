use cjin_store::{ReadOnlyRefusal, Unusable};
use crate::Latch;

pub(super) fn mark(latch: &Latch, permit: &dyn cjin_runner::Permit, call: &str, error: String) {
    permit.shut(std::time::Instant::now());
    if ReadOnlyRefusal::of(&error).is_some() {
        latch.refused.get_or_init(|| error);
        return;
    }
    latch.unusable.get_or_init(|| Unusable::of(&error).unwrap_or_else(|| Unusable::new(format!("{call}: {error}"))).to_string());
}

#[cfg(test)]
#[path = "mark_tests.rs"]
mod tests;
