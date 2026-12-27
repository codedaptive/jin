use crate::{PruneContext, PruneCut};
use cjin_runner::StopKind;
use cjin_store::Prune;

pub fn saving_prune(ctx: &PruneContext<'_>) -> Result<Prune, PruneCut> {
    match crate::prune_request(ctx) {
        Ok(prune) => Ok(prune),
        Err(stop) => match stop.kind {
            StopKind::Bound => Err(PruneCut::Bound),
            StopKind::Ended | StopKind::Refused => Err(PruneCut::Told),
            StopKind::PassedOver => Ok(Prune { versions: vec![], live: None }),
        },
    }
}
