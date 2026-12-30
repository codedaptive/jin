use crate::cases::Listed;
use crate::queued_receipt::QueuedReceipt;
use crate::scope::Scope;
use cjin_cases::TestCase;
use cjin_discovery::path_of;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

#[derive(Default)]
pub(crate) struct WatchWork {
    pub receipts: Vec<QueuedReceipt>,
    pub listings_saved: usize,
    pub told: bool,
    pub closed: bool,
    pub cut: Option<Instant>,
    pub placement: Option<cjin_runner::RunFault>,
    pub cases: BTreeMap<String, Vec<TestCase>>,
    pub dependent_nodes: BTreeMap<String, BTreeSet<String>>,
}

impl WatchWork {
    pub fn at_bound(&mut self) {
        self.cut = cjin_runner::deadline().filter(|end| *end <= Instant::now());
    }

    pub fn capture(
        &mut self, scope: &Scope, listed: BTreeMap<String, Vec<Listed>>, wants: &BTreeMap<(String, String), BTreeSet<String>>,
    ) {
        for (source, tests) in listed {
            let Some(root) = path_of(&source) else { continue };
            let nodes = self.dependent_nodes.entry(source.clone()).or_default();
            for entry in &self.receipts {
                let (id, level) = (&entry.receipt.node, &entry.receipt.level);
                if scope.overlaps(id, root) || tests.iter().any(|test| test.belongs_to(scope, id, level))
                    || wants.get(&(id.clone(), level.clone())).is_none_or(|wanted| wanted.contains(&source)) {
                    nodes.insert(id.clone());
                }
            }
            let selected = tests.into_iter().filter(|test| wants.iter().any(|((id, level), sources)| {
                sources.contains(&source) && test.belongs_to(scope, id, level)
            })).map(|test| test.case).collect();
            self.cases.insert(source, selected);
        }
    }
}
