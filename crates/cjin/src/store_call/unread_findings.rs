use super::{Named, StoreCall};
use cjin_store::{Unread, UnreadKind};

impl StoreCall {
    pub(crate) fn unread_findings(&self, findings: Vec<Unread>) -> Vec<String> {
        let mut named = self.named.lock().unwrap_or_else(|e| e.into_inner());
        findings
            .into_iter()
            .filter(|unread| match &unread.kind {
                UnreadKind::ResultRecord { id: Some(id), .. } => named.insert(Named::Result(id.clone())),
                _ => true,
            })
            .map(|unread| unread.to_string())
            .collect()
    }
}

#[cfg(test)]
#[path = "unread_findings_tests.rs"]
mod tests;
