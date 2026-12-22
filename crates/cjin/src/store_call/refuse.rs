use super::StoreCall;
use crate::internal_path::INTERNAL_PATH;
use crate::tool_fault::tool_fault;
use cjin_store::ReadOnlyRefusal;

impl StoreCall {
    pub(crate) fn refuse(&self, why: &str) -> Option<String> {
        let refusal = ReadOnlyRefusal::of(why)?;
        let mut kept = self.refused.lock().unwrap_or_else(|e| e.into_inner());
        Some(kept.get_or_insert_with(|| tool_fault(
            "internal",
            INTERNAL_PATH,
            &format!("a write reached a store Jin opened read-only and the store refused it ({}).", refusal.call),
        )).clone())
    }
}

#[cfg(test)]
#[path = "refuse_tests.rs"]
mod tests;
