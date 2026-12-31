use crate::Report;

impl Report {
    pub fn keep_first_unkept_line(&mut self, line: &str) {
        self.unkept_line.get_or_insert_with(|| line.to_owned());
    }
}
