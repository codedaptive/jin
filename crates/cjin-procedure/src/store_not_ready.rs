use cjin_cases::ToolFault;

pub(crate) fn store_not_ready() -> ToolFault {
    ToolFault::new("store-not-ready", "The same command once the store is ready; if it stays slow, ccjin prune first")
}
