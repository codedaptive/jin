//! OutsideReads::kept: a check's outside state for an answer from a receipt, each input read at most once until a check
//! that runs reads its inputs fresh (spec s8:278).
use super::outside_entries::outside_entries;
use super::outside_reads::OutsideReads;
use checks::Check;
use receipts::OutsideEntry;
use std::path::Path;

impl OutsideReads {
    /// `check`'s outside states in its declared order, in the repository at `top`. An entry with a kept read is served
    /// from it; the others are read now with the reads' reader (`runners::outside_state` unless set) and kept. A read
    /// that fails is the error, naming the entry, and nothing of that read is kept.
    pub(crate) fn kept(&mut self, check: &Check, top: &Path) -> Result<Vec<OutsideEntry>, String> {
        let missing = check.outside.iter().filter(|entry| !self.kept.contains_key(*entry)).cloned().collect();
        let missing = Check { outside: missing, ..check.clone() };
        let read = outside_entries((self.read.unwrap_or(runners::outside_state))(&missing, top)?);
        self.kept.extend(read.into_iter().map(|OutsideEntry { entry, state }| (entry, state)));
        Ok(check
            .outside
            .iter()
            .filter_map(|entry| Some(OutsideEntry { entry: entry.clone(), state: self.kept.get(entry)?.clone() }))
            .collect())
    }
}
