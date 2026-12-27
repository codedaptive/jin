use crate::Report;

impl Report {
    pub(crate) fn shown_findings(&self) -> impl Iterator<Item = &String> {
        let ending = self.unkept_is_ending();
        self.findings.iter().filter(move |line| Some(line.as_str()) != ending)
    }
}
