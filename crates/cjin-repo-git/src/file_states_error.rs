use cjin_runner::RunFault;

pub(crate) fn file_states_error(rev: &str, e: RunFault) -> RunFault {
    match e {
        RunFault::Stopped(..) => e,
        RunFault::Failed(ref text) if cjin_runner::passes_through(text) => e,
        RunFault::Failed(text) => RunFault::Failed(format!("{rev} is not a revision here ({text}).")),
    }
}
