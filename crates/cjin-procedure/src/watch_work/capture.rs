use super::WatchWork;
use crate::cases::Listed;
use crate::scope::Scope;
use cjin_discovery::{path_of, StagedListing};
use std::collections::{BTreeMap, BTreeSet};

impl WatchWork {
    pub fn capture(
        &mut self, scope: &Scope, listed: &BTreeMap<String, Vec<Listed>>, wants: &BTreeMap<(String, String), BTreeSet<String>>,
        listings: Vec<StagedListing>,
    ) {
        for listing in &listings {
            let source = &listing.source;
            let Some(root) = path_of(source) else { continue };
            let tests = listed.get(source).map(Vec::as_slice).unwrap_or_default();
            let nodes = self.dependent_nodes.entry(listing.id.clone()).or_default();
            for entry in &self.receipts {
                let (id, level) = (&entry.receipt.node, &entry.receipt.level);
                if scope.overlaps(id, root) || tests.iter().any(|test| test.belongs_to(scope, id, level))
                    || wants.get(&(id.clone(), level.clone())).is_some_and(|wanted| wanted.contains(source)) {
                    nodes.insert(id.clone());
                }
            }
            let selected = tests.iter().filter(|test| wants.iter().any(|((id, level), sources)| {
                sources.contains(source) && test.belongs_to(scope, id, level)
            })).map(|test| test.case.clone()).collect();
            self.cases.insert(listing.id.clone(), selected);
        }
        self.listings.extend(listings);
    }
}
