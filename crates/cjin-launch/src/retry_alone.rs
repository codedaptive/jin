use super::{stops, Batch, Outcome};
use cjin_cases::TestCase;
use cjin_runner::RunError;

pub(super) fn retry_alone(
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
            Err(error @ RunError::NeverStarted { .. }) => {
                stop();
                save(vec![(at, Some(Err(error)))]);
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
