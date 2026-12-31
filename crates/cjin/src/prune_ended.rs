use cjin_procedure::PruneCut;
use cjin_runner::{RunFault, StopKind};

pub(crate) fn prune_ended(pruned: Result<(), PruneCut>) -> Result<(), RunFault> {
    match pruned {
        Ok(()) | Err(PruneCut::Bound) => Ok(()),
        Err(PruneCut::Told) => Err(RunFault::Stopped(StopKind::Ended, String::new())),
    }
}
