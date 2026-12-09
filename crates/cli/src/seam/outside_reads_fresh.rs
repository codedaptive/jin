//! OutsideReads::fresh: a check's outside state read anew, before a run takes its locks and again under them, just
//! before its command starts (spec s8:278).
use super::outside_entries::outside_entries;
use super::outside_reads::OutsideReads;
use checks::Check;
use receipts::OutsideEntry;
use std::path::Path;

impl OutsideReads {
    /// Drops every kept read, then reads `check`'s outside inputs in the repository at `top` now with the reads' reader
    /// (`runners::outside_state` unless set), in its declared order, keeping none of them: the command about to start
    /// may change them. A read that fails is the error, naming the entry.
    pub(crate) fn fresh(&mut self, check: &Check, top: &Path) -> Result<Vec<OutsideEntry>, String> {
        self.kept.clear();
        Ok(outside_entries((self.read.unwrap_or(runners::outside_state))(check, top)?))
    }
}
