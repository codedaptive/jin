use crate::Report;

impl Report {
    pub fn ending_held(&self) -> bool {
        self.stop_kind.iter().any(|kind| kind.is_ending()) && !self.stop_kind.iter().any(|kind| kind.is_real())
    }
}
