//! OutsideReads::fresh: a check's outside state read just before its command starts (spec s8:278).
use super::outside_entries::outside_entries;
use super::outside_reads::OutsideReads;
use checks::Check;
use receipts::OutsideEntry;
use std::path::Path;

impl OutsideReads {
    /// Drops every kept read, then reads `check`'s outside inputs in the repository at `top` now, in its declared
    /// order, keeping none of them: the command about to start may change them. A read that fails is the error,
    /// naming the entry.
    pub(crate) fn fresh(&mut self, check: &Check, top: &Path) -> Result<Vec<OutsideEntry>, String> {
        self.kept.clear();
        Ok(outside_entries(runners::outside_state(check, top)?))
    }
}
