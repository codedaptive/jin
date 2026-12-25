use crate::{cut_answer::CutAnswer, CliTing};
use std::time::Instant;

impl CliTing {
    pub(crate) fn cut_or<E: CutAnswer>(&self, own_end: Option<Instant>, state: E) -> E {
        if self.within_cut(own_end) { E::cut() } else { state }
    }
}
