use crate::root_listings_saved::root_listings_saved;
use crate::watch_decision::WatchDecision;
use crate::watch_work::WatchWork;
use crate::World;
use cjin_discovery::{path_of, stranded_lines, MissingStore, StagedListing};
use cjin_report::Report;
use cjin_rows::{written_name, Ran};
use cjin_runner::Unkept;
use std::collections::BTreeSet;

impl WatchWork {
    pub(super) fn pend_listings(&self, report: &mut Report, decision: &WatchDecision, listings: &[StagedListing]) {
        if decision.told {
            return;
        }
        for listing in listings.iter().filter(|l| decision.withdraw_listing(&l.id)) {
            let pending = self.cases.get(&listing.source).into_iter().flatten()
                .filter(|case| !report.ran.iter().any(|run| run.case.id == case.id))
                .map(|case| (case.clone(), vec![listing.source.clone()])).collect();
            crate::pend_picks::pend_picks(pending, report);
        }
        report.remaining = report.pending.len();
    }

    pub(super) fn settle_listings(
        &mut self, world: &World, missing: &MissingStore, report: &mut Report, decision: &WatchDecision,
        listings: Vec<StagedListing>, saved: bool,
    ) -> BTreeSet<String> {
        let mut blocked = BTreeSet::new();
        let mut kept = Vec::new();
        for listing in listings {
            let source = listing.source;
            if !decision.withdraw_listing(&listing.id) {
                kept.push(source);
                continue;
            }
            if decision.told {
                continue;
            }
            report.total_unknown = true;
            if let Some(nodes) = self.dependent_nodes.get(&source) {
                blocked.extend(nodes.iter().cloned());
            } else {
                self.receipts.clear();
            }
            let path = (!decision.unjudged()).then(|| decision.listings[&listing.id].as_str());
            self.spoiled_listing(world, missing, report, &source, path);
        }
        if saved {
            self.listings_saved += root_listings_saved(world.config, &kept);
        }
        if report.unkept_line.is_some() && report.exit == 0 {
            report.exit = cjin_report::finish::exit_code(report);
        }
        blocked
    }

    fn spoiled_listing(&self, world: &World, missing: &MissingStore, report: &mut Report, source: &str, path: Option<&str>) {
        let root = path_of(source).unwrap_or(source);
        if let Some(path) = path {
            let tests: Vec<_> = self.cases.get(source).into_iter().flatten()
                .filter(|case| report.pending.iter().any(|(pending, _)| pending.id == case.id))
                .map(|case| case.id.clone()).collect();
            let message = Unkept::Changed(path.to_owned()).message(Ran::Listing { root: written_name(root), tests_left: &tests });
            let line = format!("{source}: {message}");
            report.keep_first_unkept_line(&line);
            report.add_finding(line);
        }
        let Some((name, _)) = source.split_once(':') else { return };
        let Some(runner) = world.config.runner(name) else { return };
        for (_, finding) in stranded_lines(&|row| world.rows.current(row), missing, runner, root) {
            report.add_finding(finding);
        }
    }
}

#[cfg(test)]
#[path = "settle_listings_tests.rs"]
mod tests;
