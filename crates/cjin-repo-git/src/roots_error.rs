use cjin_runner::RunFault;

pub(crate) fn roots_error(e: RunFault) -> RunFault {
    match e {
        RunFault::Stopped(..) => e,
        RunFault::Failed(ref text) if cjin_runner::passes_through(text) => e,
        RunFault::Failed(text) => RunFault::Failed(format!("{text}. Commit once before proving.")),
    }
}
