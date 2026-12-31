use crate::builds_from_once::BuildsFromOnce;
use crate::pend_picks::pend_picks;
use crate::prove::Run;
use crate::selection::Selection;
use cjin_report::Report;
use std::collections::BTreeSet;

impl Run<'_> {
    pub(crate) fn pend_unclassified(&self, selections: &[(String, String, &Selection)], report: &mut Report) {
        let once = BuildsFromOnce::new(self.world.config, self.world.runners);
        let listed: BTreeSet<&str> = self.listed.values().flatten().map(|listed| listed.case.id.as_str()).collect();
        let picks = self.listing_cut.unclassified.iter().filter(|case| !listed.contains(case.id.as_str())).map(|case| {
            let mut why: Vec<String> = selections.iter()
                .flat_map(|(id, level, picked)| self.why_unclassified(&once, id, level, case, picked)).collect();
            why.dedup();
            (case.clone(), why)
        });
        pend_picks(picks.filter(|(_, why)| !why.is_empty()).collect(), report);
    }
}
