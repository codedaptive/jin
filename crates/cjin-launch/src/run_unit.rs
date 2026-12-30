use cjin_cases::TestCase;
use cjin_runner::{Ending, FatalReach, MetFault, RunError, StopKind, TestRun};

type Attempt = Result<TestRun, RunError>;
type Batch = Vec<(usize, Option<Attempt>)>;
type Outcome = Result<Vec<TestRun>, RunError>;

pub(super) fn run_unit(
    unit: &[&TestCase],
    gate: impl Fn() -> bool,
    fits: impl Fn(&[&TestCase]) -> bool,
    stop: impl Fn(),
    mut attempt: impl FnMut(&[&TestCase]) -> Option<Outcome>,
    mut publish: impl FnMut(Batch, Option<MetFault>) -> bool,
) -> Batch {
    let mut launch = |cases: &[&TestCase]| {
        if !gate() { stop(); return None; }
        if !fits(cases) { return None; }
        attempt(cases)
    };
    let mut pending = vec![true; unit.len()];
    let mut save = |batch: Batch, late| {
        for (at, _) in &batch { pending[*at] = false; }
        if batch.is_empty() || publish(batch, late) { return true; }
        stop();
        false
    };
    let mut from = 0;
    while from < unit.len() {
        let rest = &unit[from..];
        let Some(outcome) = launch(rest) else { break };
        let kept = match part(rest, outcome) {
            Part::Results(kept) => kept,
            Part::Unfinished(message, kept, fault) => {
                save(unfinished(from, message, kept, fault), None);
                break;
            }
            Part::Bounded(message, kind, kept, fault) => {
                stop();
                let (batch, late) = bounded(from, rest.len(), message, kind, kept, fault);
                save(batch, late);
                break;
            }
            Part::NeverStarted(message, kind, fault) => {
                stop();
                let error = RunError::from(Ending::NeverStarted { message, stop: kind }).with_fault(fault);
                save((from..unit.len()).map(|at| (at, Some(Err(error.clone())))).collect(), None);
                break;
            }
            Part::Error(error) => {
                if stops(&error) { stop(); }
                save(match error.ending {
                    Ending::LeftOut(..) | Ending::Pending { .. } => pending_batch(from, unit.len() - from, error),
                    _ => fatal_batch(from, error),
                }, None);
                break;
            }
        };
        let n = kept.len();
        let mut retries = Vec::new();
        let mut batch = Vec::new();
        for (at, run) in (from..).zip(kept) {
            match run {
                Some(run) => batch.push((at, Some(Ok(run)))),
                None => retries.push(at),
            }
        }
        if !save(batch, None) || !retry_alone(unit, retries, &mut launch, &stop, &mut save) {
            break;
        }
        from += n;
    }
    pending.into_iter().enumerate().filter_map(|(at, left)| left.then_some((at, None))).collect()
}

fn stops(error: &RunError) -> bool {
    let every = |line: String| FatalReach::of(&line) == FatalReach::EveryLaunch;
    error.fatal_line().is_some_and(every) || matches!(error.ending, Ending::Pending { .. })
        && error.faults.iter().any(|met| every(met.fault.error(&met.cause)))
}

enum Part {
    Results(Vec<Option<TestRun>>),
    Unfinished(String, Vec<Option<TestRun>>, Option<MetFault>),
    Bounded(String, StopKind, Vec<Option<TestRun>>, Option<MetFault>),
    NeverStarted(String, StopKind, Option<MetFault>),
    Error(RunError),
}

fn part(rest: &[&TestCase], outcome: Outcome) -> Part {
    let valid = 1..=rest.len();
    match outcome {
        Ok(runs) if valid.contains(&runs.len()) => Part::Results(runs.into_iter().map(Some).collect()),
        Err(RunError { ending: Ending::Partial, kept, .. }) if valid.contains(&kept.len()) => Part::Results(kept),
        Err(RunError { ending: Ending::Bounded { message, stop }, kept, faults, .. }) =>
            Part::Bounded(message, stop, kept, faults.into_iter().next()),
        Err(RunError { ending: Ending::NeverStarted { message, stop }, faults, .. }) =>
            Part::NeverStarted(message, stop, faults.into_iter().next()),
        Err(RunError { ending: Ending::Unfinished { message }, mut kept, faults, .. }) if kept.len() <= rest.len() => {
            kept.resize(rest.len(), None);
            Part::Unfinished(message, kept, faults.into_iter().next())
        }
        Err(RunError { ending: Ending::Unfinished { message }, kept, faults, .. }) => {
            Part::Error(too_many(&rest[0].id, kept.len(), rest.len(), &message, faults.first()))
        }
        Err(e) if rest.len() == 1 || matches!(e.ending, Ending::LeftOut(..) | Ending::Fatal(_)
            | Ending::Pending { unkept: Some(_), .. }) || stops(&e) => Part::Error(e),
        _ if rest.len() == 1 => Part::Error(RunError::unknown(&rest[0].id)),
        Err(e) if matches!(e.ending, Ending::Pending { .. }) && e.kept.iter().any(Option::is_some) => Part::Error(e),
        _ => Part::Results(vec![None; rest.len()]),
    }
}

fn unfinished(from: usize, message: String, kept: Vec<Option<TestRun>>, mut fault: Option<MetFault>) -> Batch {
    let mut batch: Batch = (from..).zip(kept).map(|(at, run)| {
        let result = run.ok_or_else(|| RunError::from(Ending::Unfinished { message: message.clone() })
            .with_fault(fault.take()));
        (at, Some(result))
    }).collect();
    if let (Some(fault), Some((_, Some(Ok(run))))) = (fault, batch.first_mut()) {
        run.fault = Some(fault);
    }
    batch
}

fn bounded(
    from: usize, len: usize, message: String, stop: StopKind, kept: Vec<Option<TestRun>>, fault: Option<MetFault>,
) -> (Batch, Option<MetFault>) {
    let mut runs = kept.into_iter();
    let batch: Batch = (from..from + len).map(|at| {
        let result = runs.next().flatten().ok_or_else(|| RunError::from(Ending::Bounded { message: message.clone(), stop })
            .with_fault(fault.clone()));
        (at, Some(result))
    }).collect();
    let late = fault.filter(|_| batch.iter().all(|(_, slot)| matches!(slot, Some(Ok(_)))));
    (batch, late)
}

#[path = "fatal_batch.rs"] mod fatal_batch;
#[path = "pending_batch.rs"] mod pending_batch;
#[path = "retry_alone.rs"] mod retry_alone;
#[path = "too_many.rs"] mod too_many;
use fatal_batch::fatal_batch;
use pending_batch::pending_batch;
use retry_alone::retry_alone;
use too_many::too_many;

#[cfg(test)]
#[path = "run_unit_tests.rs"]
mod tests;
