use crate::{Report, StopKind};

impl Report {
    pub fn real_stop(&mut self, kind: StopKind, line: String) -> Option<String> {
        let ending = self.stop_kind.is_some_and(StopKind::is_ending);
        if self.stop_line.is_some() && !ending {
            return Some(line);
        }
        if ending {
            self.exit = 1;
        }
        if let Some(displaced) = self.stop_line.replace(line).filter(|displaced| !self.findings.contains(displaced)) {
            self.findings.push(displaced);
        }
        self.stop_kind = Some(kind);
        self.stop_kept = None;
        None
    }
}
