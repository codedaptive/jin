use crate::Report;

impl Report {
    pub(crate) fn unkept_is_ending(&self) -> Option<&str> {
        self.unkept_line.as_deref().filter(|_| self.exit == 5 && self.stop_line.is_none())
    }
}
