use cjin_cases::{ToolFault, NO_TEMP_FOLDER};
use cjin_discovery::Refused;
use std::collections::BTreeSet;

pub(crate) fn temp_fault(refused: &Refused) -> Option<(String, BTreeSet<String>)> {
    let mut first = None;
    let mut sources = BTreeSet::new();
    for (source, message) in &refused.faulted {
        if ToolFault::from_text(message).is_some_and(|fault| fault.reason == NO_TEMP_FOLDER) {
            first.get_or_insert_with(|| format!("4:{message}"));
            sources.insert(source.clone());
        }
    }
    first.map(|text| (text, sources))
}
