use super::Forgetting;

impl Forgetting<'_> {
    pub fn passes() -> Self {
        Self { kept: &[], only_passes: true, leaves_unread: false }
    }
}
