use super::Forgetting;

impl Forgetting<'_> {
    pub fn forgets_unkept(&self, outcome: Option<&str>) -> bool {
        match outcome {
            Some(outcome) => !self.only_passes || outcome == "pass",
            None => !self.leaves_unread && !self.only_passes,
        }
    }
}
