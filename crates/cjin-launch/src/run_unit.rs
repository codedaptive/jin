use cjin_cases::TestCase;
use cjin_runner::{MetFault, RunError, StopKind, TestRun};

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
    let mut first = true;
    let mut launch = |cases: &[&TestCase]| {
        if !gate() {
            stop();
            return None;
        }
        if !first && !fits(cases) { return None; }
        first = false;
        attempt(cases)
    };
    let mut pending = vec![true; unit.len()];
    let mut save = |batch: Batch, late| {
        for (at, _) in &batch {
            pending[*at] = false;
        }
        if batch.is_empty() || publish(batch, late) {
            return true;
        }
        stop();
        false
    };
    let mut from = 0;
    while from < unit.len() {
        let rest = &unit[from..];
        let Some(outcome) = launch(rest) else { break };
        let kept = match part(rest, outcome) {
            Part::Results(kept) => kept,
            Part::Bounded(message, kind, kept, fault) => {
                stop();
                let (batch, late) = bounded(from, rest.len(), message, kind, kept, fault);
                save(batch, late);
                break;
            }
            Part::NeverStarted(message, kind, fault) => {
                stop();
                let error = RunError::NeverStarted { message, stop: kind, fault };
                save((from..unit.len()).map(|at| (at, Some(Err(error.clone())))).collect(), None);
                break;
            }
            Part::Error(error) => {
                if stops(&error) { stop(); }
                let batch = match error {
                    RunError::LeftOut(_) => (from..unit.len()).map(|at| (at, Some(Err(error.clone())))).collect(),
                    _ => vec![(from, Some(Err(error)))],
                };
                save(batch, None);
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
    matches!(error, RunError::Fatal(_))
}

enum Part {
    Results(Vec<Option<TestRun>>),
    Bounded(String, StopKind, Vec<Option<TestRun>>, Option<MetFault>),
    NeverStarted(String, StopKind, Option<MetFault>),
    Error(RunError),
}

fn part(rest: &[&TestCase], outcome: Outcome) -> Part {
    let valid = 1..=rest.len();
    match outcome {
        Ok(runs) if valid.contains(&runs.len()) => Part::Results(runs.into_iter().map(Some).collect()),
        Err(RunError::Partial(kept)) if valid.contains(&kept.len()) => Part::Results(kept),
        Err(RunError::Bounded { message, stop, kept, fault }) => Part::Bounded(message, stop, kept, fault),
        Err(RunError::NeverStarted { message, stop, fault }) => Part::NeverStarted(message, stop, fault),
        Err(e @ RunError::LeftOut(_)) => Part::Error(e),
        Err(e) if rest.len() == 1 || stops(&e) => Part::Error(e),
        _ if rest.len() == 1 => Part::Error(RunError::unknown(&rest[0].id)),
        _ => Part::Results(vec![None; rest.len()]),
    }
}

fn bounded(
    from: usize, len: usize, message: String, stop: StopKind, kept: Vec<Option<TestRun>>, fault: Option<MetFault>,
) -> (Batch, Option<MetFault>) {
    let mut runs = kept.into_iter();
    let batch: Batch = (from..from + len).map(|at| {
        let result = runs.next().flatten().ok_or_else(|| RunError::Bounded {
            message: message.clone(), stop, kept: Vec::new(), fault: fault.clone(),
        });
        (at, Some(result))
    }).collect();
    let late = fault.filter(|_| batch.iter().all(|(_, slot)| matches!(slot, Some(Ok(_)))));
    (batch, late)
}

#[path = "retry_alone.rs"]
mod retry_alone;
use retry_alone::retry_alone;

#[cfg(test)]
#[path = "run_unit_tests.rs"]
mod tests;
