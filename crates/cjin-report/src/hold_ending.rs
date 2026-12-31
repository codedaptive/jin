use crate::Report;

impl Report {
    pub fn hold_ending(&mut self, line: String) {
        if !self.held_endings.iter().any(|(_, held)| *held == line) {
            self.held_endings.push((self.findings.len(), line));
        }
    }
}
