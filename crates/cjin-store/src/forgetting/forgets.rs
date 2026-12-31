use super::Forgetting;

impl Forgetting<'_> {
    pub fn forgets(&self, id: &str, outcome: Option<&str>) -> bool {
        !self.kept.iter().any(|k| k == id) && self.forgets_unkept(outcome)
    }
}
