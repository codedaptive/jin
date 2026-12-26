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
    mut publish: impl FnMut(Batch) -> bool,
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
    let mut save = |batch: Batch| {
        for (at, _) in &batch {
            pending[*at] = false;
        }
        if batch.is_empty() || publish(batch) {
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
                save(bounded(from, rest.len(), message, kind, kept, fault));
                break;
            }
            Part::Error(error) => {
                if stops(&error) { stop(); }
                let batch = match error {
                    RunError::LeftOut(_) => (from..unit.len()).map(|at| (at, Some(Err(error.clone())))).collect(),
                    _ => vec![(from, Some(Err(error)))],
                };
                save(batch);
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
        if !save(batch) || !retry_alone(unit, retries, &mut launch, &stop, &mut save) {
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
    Error(RunError),
}

fn part(rest: &[&TestCase], outcome: Outcome) -> Part {
    let valid = 1..=rest.len();
    match outcome {
        Ok(runs) if valid.contains(&runs.len()) => Part::Results(runs.into_iter().map(Some).collect()),
        Err(RunError::Partial(kept)) if valid.contains(&kept.len()) => Part::Results(kept),
        Err(RunError::Bounded { message, stop, kept, fault }) => Part::Bounded(message, stop, kept, fault),
        Err(e @ RunError::LeftOut(_)) => Part::Error(e),
        Err(e) if rest.len() == 1 || stops(&e) => Part::Error(e),
        _ if rest.len() == 1 => Part::Error(RunError::unknown(&rest[0].id)),
        _ => Part::Results(vec![None; rest.len()]),
    }
}

fn bounded(
    from: usize, len: usize, message: String, stop: StopKind, kept: Vec<Option<TestRun>>, fault: Option<MetFault>,
) -> Batch {
    let mut runs = kept.into_iter();
    (from..from + len).map(|at| {
        let result = runs.next().flatten().ok_or_else(|| RunError::Bounded {
            message: message.clone(), stop, kept: Vec::new(), fault: fault.clone(),
        });
        (at, Some(result))
    }).collect()
}

fn retry_alone(
    unit: &[&TestCase],
    retries: Vec<usize>,
    launch: &mut impl FnMut(&[&TestCase]) -> Option<Outcome>,
    stop: &impl Fn(),
    save: &mut impl FnMut(Batch) -> bool,
) -> bool {
    for at in retries {
        let Some(outcome) = launch(&unit[at..=at]) else { return false };
        let unknown = || RunError::unknown(&unit[at].id);
        let result = match outcome {
            Ok(mut runs) if runs.len() == 1 => Ok(runs.remove(0)),
            Err(RunError::Partial(mut kept)) if kept.len() == 1 => kept.remove(0).ok_or_else(unknown),
            Err(RunError::Bounded { message, stop: kind, mut kept, fault }) => {
                stop();
                let result = kept.pop().flatten().ok_or(RunError::Bounded { message, stop: kind, kept: Vec::new(), fault });
                save(vec![(at, Some(result))]);
                return false;
            }
            Ok(_) => Err(unknown()),
            Err(error) => Err(error),
        };
        let fatal = result.as_ref().is_err_and(stops);
        if fatal { stop(); }
        if !save(vec![(at, Some(result))]) || fatal { return false; }
    }
    true
}

#[cfg(test)]
#[path = "run_unit_tests.rs"]
mod tests;
