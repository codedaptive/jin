use crate::watch_work::WatchWork;
use crate::World;
use cjin_discovery::{path_of, stranded_lines, MissingStore, StagedListing};
use cjin_report::Report;
use cjin_rows::{written_name, Ran};
use cjin_runner::Unkept;

impl WatchWork {
    pub(super) fn spoiled_listing(
        &self, world: &World, missing: &MissingStore, report: &mut Report, listing: &StagedListing, path: Option<&String>,
    ) {
        let source = &listing.source;
        let root = path_of(source).unwrap_or(source);
        if let Some(path) = path {
            self.note_listing_change(report, listing, root, path);
        }
        let Some((name, _)) = source.split_once(':') else { return };
        let Some(runner) = world.config.runner(name) else { return };
        for (_, finding) in stranded_lines(&|row| world.rows.current(row), missing, runner, root) {
            report.add_finding(finding);
        }
    }

    fn note_listing_change(&self, report: &mut Report, listing: &StagedListing, root: &str, path: &str) {
        let tests: Vec<_> = self.cases.get(&listing.id).into_iter().flatten()
            .filter(|case| report.pending.iter().any(|(pending, _)| pending.id == case.id))
            .map(|case| case.id.clone()).collect();
        let message = Unkept::Changed(path.to_owned()).message(Ran::Listing { root: written_name(root), tests_left: &tests });
        let line = format!("{}: {message}", listing.source);
        report.keep_first_unkept_line(&line);
        report.add_finding(line);
    }
}

#[cfg(test)]
#[path = "spoiled_listing_tests.rs"]
mod tests;
