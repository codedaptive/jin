use cjin_tracer::Unfinished;
use procio::Outcome;

pub(super) fn unfinished(outcome: &Outcome) -> Option<Unfinished> {
    match outcome {
        Outcome::CouldNotFinish { reason, met } => Some(Unfinished { cause: reason.clone(), met: *met }),
        _ => None,
    }
}
