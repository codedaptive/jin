use super::{Decision, Run};
use cjin_report::Report;
use std::collections::{BTreeMap, BTreeSet};

impl Run<'_> {
    pub(crate) fn unlistable(&self, report: &mut Report)
        -> Result<(BTreeMap<(String, String), String>, BTreeSet<String>), String> {
        let mut out = BTreeMap::new();
        let mut available = BTreeSet::new();
        for (id, level) in &self.order {
            let Some(Decision::Picked(picked)) = self.decided.get(&(id.clone(), level.clone())) else { continue };
            let (roots, faulted) = self.needed(id, picked)?;
            for (source, message) in faulted {
                crate::cases::listing_fault(report, &source, &message);
                out.entry((id.clone(), level.clone())).or_insert_with(|| {
                    format!("its tests cannot be known: a tool fault prevented checking the listing of {source}.")
                });
            }
            let sources: BTreeSet<String> = roots.into_iter().map(|(runner, target)| format!("{runner}:{target}")).collect();
            for source in &sources {
                if let Some(why) = self.listing_failed(source)? {
                    out.entry((id.clone(), level.clone())).or_insert(format!(
                        "its tests cannot be known: the last listing of {source} failed for the files it holds now ({why}). Fix \
                         what stopped it."
                    ));
                }
            }
            if !out.contains_key(&(id.clone(), level.clone())) {
                available.extend(sources);
            }
        }
        Ok((out, available))
    }
}
