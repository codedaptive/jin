use crate::context::Context;
use crate::missing_reads::MissingReads;
use crate::runners::Runners;
use crate::store_call::StoreCall;
use ccsrv_db::OpenMode;
use cjin_procedure::BoundedRows;
use cjin_store::Store;
use std::collections::BTreeSet;
use std::time::{Duration, SystemTime};

#[allow(clippy::too_many_arguments)]
pub(crate) fn with_joined_runners<T>(
    ctx: &Context,
    db: &(dyn Store + Sync),
    call: &StoreCall,
    events: &(dyn Fn(SystemTime) -> (BTreeSet<String>, bool) + Sync),
    ting: Option<&(dyn cjin_ting::Ting + Sync)>,
    clock: &(dyn Fn() -> Duration + Sync),
    plan: bool,
    base: Option<String>,
    launch: Option<&(dyn Fn() + Sync)>,
    body: impl FnOnce(&Runners<'_>, &BoundedRows<'_>) -> T,
) -> T {
    let reads = MissingReads::new(db, call, if plan { OpenMode::ReadOnly } else { OpenMode::Write });
    let bounded = BoundedRows::new(&ctx.evaluator, clock, cjin_procedure::CHECK_BUDGET);
    let runners = Runners::new(ctx, &bounded, &reads, events, ting, plan).with_base(base);
    let runners = match launch {
        Some(launch) => runners.with_launch(launch),
        None => runners,
    };
    body(&runners, &bounded)
}
