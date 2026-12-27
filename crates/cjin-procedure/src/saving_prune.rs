use crate::{PruneContext, PruneCut};
use cjin_runner::{RunFault, StopKind};
use cjin_store::Prune;

pub fn saving_prune(ctx: &PruneContext<'_>) -> Result<Prune, PruneCut> {
    crate::prune_request(ctx).map_err(|fault| match fault {
        RunFault::Stopped(StopKind::Bound, _) => PruneCut::Bound,
        RunFault::Stopped(StopKind::Ended | StopKind::Refused, _) => PruneCut::Told,
        RunFault::Failed(_) => unreachable!("prune_request answers a failed git read with no live set"),
    })
}
