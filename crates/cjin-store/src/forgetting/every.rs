use super::Forgetting;

impl Forgetting<'_> {
    pub fn every() -> Self {
        Self { kept: &[], only_passes: false, leaves_unread: false }
    }
}
