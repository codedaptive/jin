use crate::CliTing;
use cjin_ting::TingError;
use std::process::Child;

impl CliTing {
    pub(crate) fn ensure_sync(&self, sync: &mut Option<(Child, cjin_runner::Family)>) -> Result<(), TingError> {
        crate::fill_slot::fill_slot(sync, || self.start_verb("sync")).map(|_| ())
    }
}
