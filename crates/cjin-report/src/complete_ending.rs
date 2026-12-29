use crate::kept_lines::kept_lines;
use crate::Report;

impl Report {
    pub fn complete_ending(&mut self, kept: Option<bool>) {
        let Some(kept) = (match (self.receipt_written, kept) {
            (Some(false), _) | (_, Some(false)) => Some(false),
            (carried, now) => carried.or(now),
        }) else {
            return;
        };
        self.receipt_written = Some(kept);
        if self.ending_held() {
            self.stop_line = self.stop_line.as_deref().map(|line| kept_lines(line, kept));
            self.stop_kept = Some(kept);
        }
        for text in self.findings.iter_mut().chain(self.refusal.as_mut()) {
            *text = kept_lines(text, kept);
        }
    }
}
