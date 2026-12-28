use super::{stops, Batch, Outcome};
use cjin_cases::TestCase;
use cjin_runner::{Ending, MetFault, RunError};

pub(super) fn retry_alone(
    unit: &[&TestCase],
    retries: Vec<usize>,
    launch: &mut impl FnMut(&[&TestCase]) -> Option<Outcome>,
    stop: &impl Fn(),
    save: &mut impl FnMut(Batch, Option<MetFault>) -> bool,
) -> bool {
    for at in retries {
        let Some(outcome) = launch(&unit[at..=at]) else { return false };
        let unknown = || RunError::unknown(&unit[at].id);
        let result = match outcome {
            Ok(mut runs) if runs.len() == 1 => Ok(runs.remove(0)),
            Err(RunError { ending: Ending::Partial, mut kept, .. }) if kept.len() == 1 => kept.remove(0).ok_or_else(unknown),
            Err(RunError { ending: Ending::Bounded { message, stop: kind }, mut kept, faults, .. }) => {
                let fault = faults.into_iter().next();
                stop();
                if let Some(run) = kept.pop().flatten() {
                    save(vec![(at, Some(Ok(run)))], fault);
                } else {
                    let error = RunError::from(Ending::Bounded { message, stop: kind }).with_fault(fault);
                    save(vec![(at, Some(Err(error)))], None);
                }
                return false;
            }
            Err(error) if matches!(error.ending, Ending::NeverStarted { .. }) => {
                stop();
                save(vec![(at, Some(Err(error)))], None);
                return false;
            }
            Err(RunError { ending: Ending::Unfinished { message }, mut kept, faults, .. }) if kept.len() <= 1 => {
                kept.resize(1, None);
                if !save(super::unfinished(at, message, kept, faults.into_iter().next()), None) { return false; }
                continue;
            }
            Err(RunError { ending: Ending::Unfinished { message }, kept, faults, .. }) => {
                Err(super::too_many(&unit[at].id, kept.len(), 1, &message, faults.first()))
            }
            Ok(_) => Err(unknown()),
            Err(error) => Err(error),
        };
        if result.as_ref().is_err_and(stops) { stop(); }
        let fatal = matches!(&result, Err(RunError { ending: Ending::Fatal(_), .. }));
        if !save(vec![(at, Some(result))], None) || fatal { return false; }
    }
    true
}
