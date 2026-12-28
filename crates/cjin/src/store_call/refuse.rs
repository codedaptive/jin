use super::StoreCall;
use cjin_cases::{ToolFault, READ_ONLY_REFUSAL};
use cjin_store::ReadOnlyRefusal;
use std::sync::atomic::Ordering;
use std::time::Instant;

impl StoreCall {
    pub(crate) fn refuse(&self, why: &str) -> Option<String> {
        let refused_call = refused_call(why)?;
        let mut kept = self.refused.lock().unwrap_or_else(|e| e.into_inner());
        Some(kept.get_or_insert_with(|| {
            *self.refused_at.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
            self.refused_first.store(!self.unusable(), Ordering::SeqCst);
            ToolFault::read_only_refusal(&refused_call)
        }).clone())
    }
}

fn refused_call(why: &str) -> Option<String> {
    if let Some(refusal) = ReadOnlyRefusal::of(why) {
        return Some(refusal.call);
    }
    if !ToolFault::is_read_only_refusal(why) {
        return None;
    }
    let cause = ToolFault::cause(why)?;
    cause.strip_prefix(READ_ONLY_REFUSAL)?.strip_prefix(" (")?.strip_suffix(").").map(String::from)
}

#[cfg(test)]
#[path = "refuse_tests.rs"]
mod tests;
