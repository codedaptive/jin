use super::Forgetting;

impl Forgetting<'_> {
    pub fn all() -> Self {
        Self { kept: &[], only_passes: false }
    }
}
