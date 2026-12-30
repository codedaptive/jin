use crate::root_listings_saved::root_listings_saved;
use crate::watch_decision::WatchDecision;
use crate::watch_work::WatchWork;
use crate::World;
use cjin_discovery::{MissingStore, StagedListing};
use cjin_report::Report;
use std::collections::BTreeSet;

impl WatchWork {
    pub(super) fn settle_listings(
        &mut self, world: &World, missing: &MissingStore, report: &mut Report, decision: &WatchDecision,
        listings: Vec<StagedListing>, saved: bool,
    ) -> BTreeSet<String> {
        let mut blocked = BTreeSet::new();
        let mut kept = Vec::new();
        for listing in listings {
            if !decision.withdraw_listing(&listing.id) {
                kept.push(listing.source);
                continue;
            }
            if decision.told {
                continue;
            }
            report.total_unknown = true;
            self.block_dependents(&listing.id, &mut blocked);
            self.spoiled_listing(world, missing, report, &listing, decision.listings.get(&listing.id));
        }
        if saved {
            self.listings_saved += root_listings_saved(world.config, &kept);
        }
        if report.unkept_line.is_some() && report.exit == 0 {
            report.exit = cjin_report::finish::exit_code(report);
        }
        blocked
    }

    fn block_dependents(&mut self, id: &str, blocked: &mut BTreeSet<String>) {
        match self.dependent_nodes.remove(id) {
            Some(nodes) => blocked.extend(nodes),
            None => self.receipts.clear(),
        }
    }
}

#[cfg(test)]
#[path = "settle_listings_tests.rs"]
mod tests;
