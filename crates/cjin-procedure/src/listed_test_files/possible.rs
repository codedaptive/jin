use super::ListedTestFiles;

impl ListedTestFiles {
    pub fn possible(&self, file: &str) -> bool {
        self.members.contains(file) || !self.answered.contains(file)
    }
}
