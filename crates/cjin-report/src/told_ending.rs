use crate::{finish, repeat_said, told_stop_line, Report};

impl Report {
    pub fn told_ending(&mut self, ended: usize) {
        self.exit = finish::exit_code(self);
        if !self.told {
            return;
        }
        match self.exit {
            5 if self.stop_line.is_none() => self.stop_line = Some(repeat_said(&told_stop_line(ended))),
            5 if self.stop_line.as_deref().is_some_and(crate::is_told_line) => {}
            1 | 4 | 5 => self.add_finding(told_stop_line(ended)),
            _ => {}
        }
    }
}
