use crate::Report;

impl Report {
    pub fn remove_finding(&mut self, at: usize) -> String {
        for (position, _) in &mut self.held_endings {
            if *position > at {
                *position -= 1;
            }
        }
        self.findings.remove(at)
    }
}
