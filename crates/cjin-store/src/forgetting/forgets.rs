use super::Forgetting;

impl Forgetting<'_> {
    pub fn forgets(&self, id: &str, outcome: Option<&str>) -> bool {
        !self.kept.iter().any(|k| k == id)
            && match outcome {
                Some(outcome) => !self.only_passes || outcome == "pass",
                None => !self.leaves_unread && !self.only_passes,
            }
    }
}
