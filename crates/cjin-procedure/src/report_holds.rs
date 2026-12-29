use crate::prove::{Decision, Run};
use cjin_report::Report;
use std::collections::BTreeSet;

impl Run<'_> {
    pub(crate) fn report_holds(&mut self, report: &mut Report, listings_checked: bool) -> Result<(), cjin_runner::RunFault> {
        if self.holds_reported {
            return Ok(());
        }
        self.holds_reported = true;
        let uncovered: BTreeSet<String> = match &self.uncovered {
            Some(nodes) => nodes.clone(),
            None => match crate::uncovered::uncovered(self.world, &self.scope, None, None) {
                Ok(found) => found.into_iter().map(|(node, _, _)| node).collect(),
                Err(error) => {
                    if let cjin_runner::RunFault::Failed(text) = &error {
                        crate::record_fault::record_fault(report, text, None);
                    }
                    return Err(error);
                }
            },
        };
        let mut first_error = None;
        let mut unreadable = BTreeSet::new();
        let mut named = BTreeSet::new();
        for key in &self.order {
            let (id, level) = key;
            if let Some(source) = self.failed.iter().chain(&self.unkept_roots)
                .find(|source| crate::path_of::path_of(source).is_some_and(|path| self.scope.overlaps(id, path))) {
                self.blocked_nodes.entry(id.clone()).or_insert_with(|| source.clone());
            }
            let Decision::Holds { receipt, tests, complete } = &self.decided[key] else { continue };
            if self.blocked_nodes.contains_key(id) || unreadable.contains(id) || uncovered.contains(id) {
                continue;
            }
            if !listings_checked {
                let failed = match self.listing_failures([id.as_str()]) {
                    Ok(failed) => failed,
                    Err(error) => {
                        unreadable.insert(id);
                        first_error.get_or_insert(error);
                        continue;
                    }
                };
                if let Some(sources) = failed.get(id) {
                    Self::block_listings(&mut self.blocked_nodes, &mut named, id, sources, report);
                    continue;
                }
            }
            let stands = if *complete { "every test" } else { "the tests it holds" };
            report.receipts.push(format!("{id} {level}: receipt {} holds ({stands}, {tests} tests).", &receipt[..12]));
            report.held += tests;
        }
        first_error.map_or(Ok(()), Err).map_err(cjin_runner::RunFault::Failed)
    }
}
