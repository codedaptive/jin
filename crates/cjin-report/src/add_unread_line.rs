use super::Report;

impl Report {
    pub fn add_unread_line(&mut self, line: String) {
        self.findings.push(line);
    }
}
