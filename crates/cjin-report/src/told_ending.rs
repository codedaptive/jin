use crate::{finish, repeat_said, told_stop_line, Report};

impl Report {
    pub fn told_ending(&mut self, ended: usize) {
        self.exit = finish::exit_code(self);
        if !self.told {
            return;
        }
        match self.exit {
            5 if self.stop_line.as_deref().is_none_or(crate::is_told_line) => {
                self.stop_kind.insert(crate::StopKind::Told);
                self.stop_line.get_or_insert_with(|| repeat_said(&told_stop_line(ended)));
            }
            1 | 4 | 5 => self.hold_ending(told_stop_line(ended)),
            _ => {}
        }
    }
}
