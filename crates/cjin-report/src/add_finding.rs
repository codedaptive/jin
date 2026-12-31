use super::Report;

impl Report {
    pub fn add_finding(&mut self, line: String) {
        if !self.findings.contains(&line) {
            self.findings.push(line);
        }
    }
}
