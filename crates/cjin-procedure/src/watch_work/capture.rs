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
                let related = scope.overlaps(id, root) || tests.iter().any(|test| test.belongs_to(scope, id, level));
                if depends_on(wants, id, level, source, related) {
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

fn depends_on(
    wants: &BTreeMap<(String, String), BTreeSet<String>>, id: &str, level: &str, source: &str, related: bool,
) -> bool {
    related || wants.get(&(id.to_owned(), level.to_owned())).is_none_or(|wanted| wanted.contains(source))
}

#[cfg(test)]
#[path = "capture_tests.rs"]
mod tests;
