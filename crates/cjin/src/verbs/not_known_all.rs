use super::not_known::NotKnown;
use super::not_known_reason::Reason;
use std::collections::BTreeSet;

impl NotKnown {
    pub(super) fn all(files: &[(String, String)], reason: Reason) -> Vec<Self> {
        let mut seen = BTreeSet::new();
        files.iter().filter(|(path, _)| seen.insert(path)).map(|(path, _)| Self {
            path: path.clone(),
            reason,
        }).collect()
    }
}
