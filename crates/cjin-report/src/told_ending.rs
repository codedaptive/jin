use crate::{finish, is_told_line, kept_clause, repeat_said, told_stop_line, Report, StopKind};

impl Report {
    pub fn told_ending(&mut self, ended: usize) {
        self.exit = finish::exit_code(self);
        if !self.told {
            return;
        }
        let primary = self.exit == 5 && self.stop_line.as_deref().is_none_or(is_told_line);
        if primary {
            self.stop_kind.insert(StopKind::Told);
        }
        if prefer_not_kept(self, primary) {
            return;
        }
        if primary {
            self.stop_line.get_or_insert_with(|| repeat_said(&told_stop_line(ended)));
        } else {
            self.hold_ending(told_stop_line(ended));
        }
    }
}

fn prefer_not_kept(report: &mut Report, primary: bool) -> bool {
    let lost = |line: &str| is_told_line(line) && line.contains(kept_clause(false));
    let mut named = report.stop_line.as_deref().is_some_and(lost);
    if !named && !report.held_endings.iter().any(|(_, line)| lost(line)) {
        return false;
    }
    let promote = primary || report.stop_line.as_deref().is_some_and(is_told_line);
    report.held_endings.retain(|(_, line)| {
        if !is_told_line(line) {
            return true;
        }
        if named || !lost(line) {
            return false;
        }
        named = true;
        if promote {
            report.stop_line = Some(if primary && !line.ends_with(&repeat_said("")) { repeat_said(line) } else { line.clone() });
        }
        !promote
    });
    true
}
