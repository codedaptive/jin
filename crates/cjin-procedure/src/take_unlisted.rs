use crate::name_listing_stops::name_listing_stops;
use crate::prove::Run;
use crate::selection::Selection;
use cjin_discovery::Refused;
use cjin_report::Report;

impl Run<'_> {
    pub(crate) fn take_unlisted(
        &mut self, selections: &[(String, String, &Selection)], refused: &mut Refused, report: &mut Report,
    ) -> Option<(String, String)> {
        let mut picked = None;
        for (index, file) in refused.uncollected.iter().enumerate() {
            if self.picks_uncollected(selections, &file.path) || self.builds_from_changed(selections, file) {
                self.picked_uncollected.insert(file.path.clone());
                picked.get_or_insert(index);
            }
        }
        let stop = name_listing_stops(refused, picked, &mut report.findings);
        self.unreadable_files.extend(std::mem::take(&mut refused.unreadable));
        self.uncollected_files.extend(std::mem::take(&mut refused.uncollected).into_iter().map(|file| file.path));
        for (source, _, cases) in std::mem::take(&mut refused.unkept) {
            self.unkept_roots.insert(source);
            self.unlisted.extend(cases);
        }
        self.unlisted.extend(refused.pending.iter().map(|(case, _)| case.clone()));
        report.pending.extend(std::mem::take(&mut refused.pending));
        stop
    }
}
