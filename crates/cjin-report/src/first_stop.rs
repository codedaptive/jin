use crate::failed::failed;
use crate::{Ran, Report, StopKind};

impl Report {
    pub fn first_stop(&mut self, answered_from: usize, ran_from: usize) {
        let line = self.answered.get(answered_from..).unwrap_or_default().iter()
            .find(|(_, answer)| failed(&answer.outcome))
            .map(|(case, answer)| answer.line(case))
            .or_else(|| self.ran.get(ran_from..)?.iter().find(|row| failed(&row.outcome)).map(Ran::line));
        if let Some(line) = line {
            self.real_stop(StopKind::Failed, line);
        }
    }
}
