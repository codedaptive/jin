use crate::{TestCase, TestKind};

impl TestCase {
    pub fn target_key(&self) -> String {
        match &self.kind {
            TestKind::Cargo { root, kind, target, .. } => format!("{root}/{kind}/{target}"),
            _ => self.file(),
        }
    }
}
