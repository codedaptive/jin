use crate::{Report, StopKind};

impl Report {
    pub fn real_stop(&mut self, kind: StopKind, line: String) -> Option<String> {
        let ending = self.ending_held();
        if self.stop_line.is_some() && !ending {
            return Some(line);
        }
        if ending {
            self.exit = 1;
        }
        if let Some(displaced) = self.stop_line.replace(line) {
            self.hold_ending(displaced);
        }
        self.stop_kind.insert(kind);
        self.stop_kept = None;
        None
    }
}
