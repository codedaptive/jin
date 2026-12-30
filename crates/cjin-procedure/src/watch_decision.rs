use std::collections::{BTreeMap, BTreeSet};

mod judge;
mod judge_listings;
mod withdraw;
mod withdraw_listing;

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct WatchDecision {
    pub told: bool,
    pub lost_runs: BTreeSet<String>,
    pub lost_listings: BTreeSet<String>,
    pub changed: BTreeMap<String, String>,
    pub listings: BTreeMap<String, String>,
}

#[cfg(test)]
#[path = "watch_decision_tests.rs"]
mod tests;
#[cfg(test)]
mod judge_listings_tests;
