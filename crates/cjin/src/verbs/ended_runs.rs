use cjin_report::Ran;

pub(super) fn ended_runs(ran: &[Ran], error: &str) -> usize {
    ran.iter().filter(|run| cjin_runner::ended_by_stop(&run.output)).count()
        + usize::from(cjin_runner::ended_by_stop(error))
}

#[cfg(test)]
#[path = "ended_runs_tests.rs"]
mod tests;
