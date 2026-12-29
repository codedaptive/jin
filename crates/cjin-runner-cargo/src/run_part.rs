use super::*;
use cjin_runner::Ending;
use cjin_rows::Reason;

impl Cargo<'_> {
    pub(super) fn run_part(
        &self, shared: std::sync::RwLockReadGuard<'_, ()>, cases: &[&TestCase],
        started: std::time::SystemTime, command: Command, known: BTreeSet<String>, names: &[&str],
    ) -> Result<Vec<TestRun>, RunError> {
        let (run, code, stop) = self.run_prepared(shared, cases, started, command, known, names)?;
        split_part(&run, code, stop, cases, names)
    }
}

fn split_part(
    run: &TestRun, code: Option<i32>, stop: Option<cjin_execution::Stop>, cases: &[&TestCase], names: &[&str],
) -> Result<Vec<TestRun>, RunError> {
    if let Some(fault) = run.fault.clone() {
        return Err(RunError::unfinished(fault, Cargo::reported(run, cjin_outcome::cargo_finished(&run.output, names).0)));
    }
    if cases.len() == 1 {
        return Ok(vec![run.clone()]);
    }
    let Some(verdicts) = cjin_outcome::cargo_file(code, &run.output, names) else {
        return Err(unfinished(run, code, stop, cases, names));
    };
    Ok(verdicts.into_iter().map(|(outcome, output)| TestRun {
        reason: Some(Reason::Reported), fault: None,
        duration_ms: run.duration_ms / cases.len() as i64, outcome, output, why: String::new(), ..run.clone()
    }).collect())
}

fn unfinished(run: &TestRun, code: Option<i32>, stop: Option<cjin_execution::Stop>, cases: &[&TestCase], names: &[&str]) -> RunError {
    let (ended, running) = match stop {
        Some(_) => cjin_outcome::cargo_finished(&run.output, names),
        None if run.reason == Some(Reason::Limit) => {
            let (ended, _) = cjin_outcome::cargo_finished(&run.output, names);
            let clear = cjin_outcome::cargo_clear_failed(&run.output, names);
            (ended.into_iter().zip(clear).map(|(ended, clear)| ended.filter(|(outcome, _)| clear && outcome == "fail")).collect(), None)
        }
        None => (cjin_outcome::cargo_failures(code, &run.output, names), None),
    };
    let share = ended.iter().flatten().count() + usize::from(running.is_some());
    let each = run.duration_ms.max(0) / share.max(1) as i64;
    let kept: Vec<Option<TestRun>> = ended.into_iter()
        .map(|ended| ended.map(|(outcome, output)| TestRun {
            reason: Some(Reason::Reported), duration_ms: each, outcome, output, why: String::new(), ..run.clone()
        }))
        .collect();
    if let Some(cjin_execution::Stop::Cut(kind)) = stop {
        return RunError::from(Ending::Bounded { message: run.why.clone(), stop: kind }).with_kept(kept);
    }
    if kept.iter().all(Option::is_none) {
        return RunError::unknown(&cases[0].id);
    }
    RunError::from(Ending::Partial).with_kept(kept)
}

#[cfg(test)]
#[path = "run_part_tests.rs"]
mod tests;
