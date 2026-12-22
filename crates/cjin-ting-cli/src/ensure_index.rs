use crate::CliTing;
use cjin_ting::TingError;
use std::process::Child;

impl CliTing {
    pub(crate) fn ensure_index(&self, slot: &mut Option<(Child, cjin_runner::Family)>) -> Result<bool, TingError> {
        crate::fill_slot::fill_slot(slot, || self.start_verb("index"))
    }
}
