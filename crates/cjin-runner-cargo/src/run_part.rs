use super::*;
use super::member_run::member_run;
use cjin_runner::Ending;
use cjin_rows::Reason;

impl Cargo<'_> {
    pub(super) fn run_part(
        &self, shared: std::sync::RwLockReadGuard<'_, ()>, cases: &[&TestCase],
        started: std::time::SystemTime, command: Command, builds: (&BTreeSet<String>, &mut cjin_runner::BuildRecords), names: &[&str],
    ) -> Result<Vec<TestRun>, RunError> {
        let (run, code, stop) = self.run_prepared(shared, cases, started, command, builds, names)?;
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
        outcome, output, why: String::new(), ..member_run(run, cases.len())
    }).collect())
}

fn unfinished(run: &TestRun, code: Option<i32>, stop: Option<cjin_execution::Stop>, cases: &[&TestCase], names: &[&str]) -> RunError {
    let ended = match stop {
        Some(_) => cjin_outcome::cargo_finished(&run.output, names).0,
        None if run.reason == Some(Reason::Limit) => {
            let (ended, _) = cjin_outcome::cargo_finished(&run.output, names);
            let clear = cjin_outcome::cargo_clear_failed(&run.output, names);
            ended.into_iter().zip(clear).map(|(ended, clear)| ended.filter(|(outcome, _)| outcome == "pass" || (clear && outcome == "fail"))).collect()
        }
        None => cjin_outcome::cargo_failures(code, &run.output, names),
    };
    let kept: Vec<Option<TestRun>> = ended.into_iter()
        .map(|ended| ended.map(|(outcome, output)| TestRun {
            reason: Some(Reason::Reported), outcome, output, why: String::new(), ..member_run(run, cases.len())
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
