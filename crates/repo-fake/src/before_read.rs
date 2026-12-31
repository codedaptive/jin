use cjin_runner::{RunFault, StopKind};

pub(crate) fn before_read() -> Result<(), RunFault> {
    if cjin_runner::stop_requested() {
        return Err(RunFault::Stopped(StopKind::Refused, cjin_runner::refused_by_stop("a git read")));
    }
    Ok(())
}
