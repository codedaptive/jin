use crate::{PruneContext, PruneCut};
use cjin_runner::StopKind;
use cjin_store::Prune;

pub fn saving_prune(ctx: &PruneContext<'_>) -> Result<Prune, PruneCut> {
    crate::prune_request(ctx).map_err(|stop| match stop.kind {
        StopKind::Bound => PruneCut::Bound,
        StopKind::Ended | StopKind::Refused => PruneCut::Told,
    })
}
