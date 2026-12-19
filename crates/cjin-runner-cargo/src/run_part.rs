use super::*;
use cjin_runner::Reason;

impl Cargo<'_> {
    pub(super) fn run_part(
        &self, shared: std::sync::RwLockReadGuard<'_, ()>, cases: &[&TestCase],
        started: std::time::SystemTime, command: Command, known: BTreeSet<String>, names: &[&str],
    ) -> Result<Vec<TestRun>, RunError> {
        let (run, code, stop) = self.run_prepared(shared, cases, started, command, known, names)?;
        let verdicts = cjin_outcome::cargo_file(code, &run.output, names);
        if cases.len() == 1 {
            return Ok(vec![run]);
        }
        if let Some(verdicts) = verdicts {
            Ok(verdicts.into_iter().map(|(outcome, output)| TestRun {
                reason: Some(Reason::Reported),
                duration_ms: run.duration_ms / cases.len() as i64, outcome, output, why: String::new(), ..run.clone()
            }).collect())
        } else {
            Err(unfinished(&run, stop, cases, names))
        }
    }
}

fn unfinished(run: &TestRun, stop: Option<cjin_execution::Stop>, cases: &[&TestCase], names: &[&str]) -> RunError {
    let (ended, running) = match stop {
        Some(_) => cjin_outcome::cargo_finished(&run.output, names),
        None => (cjin_outcome::cargo_failures(&run.output, names), None),
    };
    let limit = cjin_runner::TEST_DEADLINE;
    let quiet = stop == Some(cjin_execution::Stop::Quiet) && running.is_some();
    let (spent, share) = match quiet {
        true => (run.duration_ms - limit.as_millis() as i64, ended.iter().flatten().count()),
        false => (run.duration_ms, ended.iter().flatten().count() + usize::from(running.is_some())),
    };
    let each = spent.max(0) / share.max(1) as i64;
    let mut kept: Vec<Option<TestRun>> = ended.into_iter()
        .map(|ended| ended.map(|(outcome, output)| TestRun {
            reason: Some(Reason::Reported), duration_ms: each, outcome, output, why: String::new(), ..run.clone()
        }))
        .collect();
    if matches!(stop, Some(cjin_execution::Stop::Bound | cjin_execution::Stop::Signal)) {
        return RunError::Bounded { message: run.why.clone(), kept };
    }
    if let (true, Some(at)) = (quiet, running) {
        let why = format!("it ran past the {} s limit on one test and was stopped: the test is slow. Make it faster, or split it.", limit.as_secs());
        let output = format!("{}\n{why}", run.output.trim_end());
        kept[at] = Some(TestRun {
            reason: Some(Reason::Limit), outcome: "error".into(), duration_ms: limit.as_millis() as i64, why, output, ..run.clone()
        });
    }
    if kept.iter().all(Option::is_none) {
        return RunError::unknown(&cases[0].id);
    }
    RunError::Partial(kept)
}

#[cfg(test)]
#[path = "run_part_tests.rs"]
mod tests;
