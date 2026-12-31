use super::bound::Bound;
use cjin_report::Report;
use std::time::{Duration, Instant};

impl Bound {
    pub(super) fn said_first(&self, first: Option<Instant>, at: usize, launched: usize, counted: bool, report: &mut Report) {
        if let Some(first) = first.filter(|_| launched > 0).map(|at| at.saturating_duration_since(self.started)) {
            report.findings.insert(at, first_launch(first, launched, counted));
            for (slot, _) in &mut report.held_endings {
                if *slot >= at { *slot += 1; }
            }
        }
    }
}

fn first_launch(first: Duration, launched: usize, counted: bool) -> String {
    let count = if counted { String::new() } else { format!("; {launched} test runs started in this invocation") };
    format!("the first test was launched {:.1} s after the start{count}.", first.as_secs_f64())
}
