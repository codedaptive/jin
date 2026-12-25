// codechi:test zit
mod stand_ins;
#[macro_use]
#[path = "stand_ins/fresh_not_ready_bound.rs"]
mod fresh_not_ready_bound;

use cjin_ting::{NotReady, TingError};

fresh_not_ready_bound_case!(silent_at_a_tied_deadline_is_ting_not_ready,
    TingError::NotReady(NotReady::Silent(1)), "Ting did not answer within 1 s", true);
