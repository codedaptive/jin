use crate::kept_lines::kept_lines;
use crate::{Report, StopKind};

impl Report {
    pub fn complete_ending(&mut self, kept: bool, launched: usize) {
        if launched == 0 {
            return;
        }
        if self.stop_kind.is_some_and(StopKind::is_ending) {
            self.stop_line = self.stop_line.as_deref().map(|line| kept_lines(line, kept));
            self.stop_kept = Some(kept);
        }
        for text in self.findings.iter_mut().chain(self.refusal.as_mut()) {
            *text = kept_lines(text, kept);
        }
    }
}
