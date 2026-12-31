use crate::ting_refusal::ting_refusal;
use cjin_ting::{Reach, TingError};
use std::collections::BTreeSet;
use std::path::Path;

pub(crate) struct TingFault<'a> {
    pub(crate) top: &'a Path,
    pub(crate) command: &'a str,
    pub(crate) left_out: &'a BTreeSet<String>,
}

impl TingFault<'_> {
    pub(crate) fn usable(&self, reach: Reach) -> Result<Reach, cjin_runner::RunFault> {
        match reach.not_ready(self.left_out) {
            Some(why) => Err(ting_refusal(self.top, self.command, TingError::NotReady(why))),
            None => Ok(reach),
        }
    }
}
