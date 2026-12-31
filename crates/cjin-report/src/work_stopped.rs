use crate::{repeat_said, Report};

impl Report {
    pub fn work_stopped(&self) -> Option<String> {
        if self.exit != 5 {
            return None;
        }
        self.stop_line.clone().or_else(|| self.unkept_is_ending().map(repeat_said))
    }
}
