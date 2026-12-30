use crate::listing_settlement::listing_settlement;
use crate::{Ask, World};
use cjin_cases::WatchCall;
use cjin_discovery::MissingStore;

pub(crate) fn watch_save_failed(world: &World, missing: &MissingStore, ask: &Ask) -> bool {
    missing.save_failed() && listing_settlement(world.config.watch.resolve(WatchCall::Prove).mode, ask.plan)
}
