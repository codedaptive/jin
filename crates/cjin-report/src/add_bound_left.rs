use super::Report;

impl Report {
    pub fn add_bound_left(&mut self, roots: &[String], tests: impl IntoIterator<Item = String>) {
        for root in roots {
            if !self.bound_left.roots.contains(root) {
                self.bound_left.roots.push(root.clone());
            }
        }
        for test in tests {
            if !self.bound_left.tests.contains(&test) {
                self.bound_left.tests.push(test);
            }
        }
    }
}
