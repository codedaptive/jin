use super::bound::Bound;
use cjin_report::Report;
use std::time::Duration;

impl Bound {
    pub(super) fn said_first(&self, at: usize, launched: usize, counted: bool, report: &mut Report) {
        if let Some(first) = self.first.get().filter(|_| launched > 0) {
            report.findings.insert(at, first_launch(*first, launched, counted));
        }
    }
}

fn first_launch(first: Duration, launched: usize, counted: bool) -> String {
    let count = if counted { String::new() } else { format!("; {launched} test runs started in this invocation") };
    format!("the first test was launched {:.1} s after the start{count}.", first.as_secs_f64())
}
