use super::Forgetting;

impl Forgetting<'_> {
    pub fn forgets(&self, id: &str, outcome: &str) -> bool {
        !self.kept.iter().any(|k| k == id) && (!self.only_passes || outcome == "pass")
    }
}
