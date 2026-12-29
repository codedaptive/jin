use crate::kept_line::kept_line;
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
            self.stop_line = self.stop_line.as_deref().map(|line| kept_line(line, kept));
            self.stop_kept = Some(kept);
        }
        let held = self.held_endings.iter_mut().map(|(_, line)| line);
        for line in held.chain(self.refusal_endings.iter_mut().map(|(_, line)| line)) {
            *line = kept_line(line, kept);
        }
    }
}
