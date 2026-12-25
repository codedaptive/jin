// codechi:test zit
mod stand_ins;
#[macro_use]
#[path = "stand_ins/fresh_not_ready_bound.rs"]
mod fresh_not_ready_bound;

use cjin_ting::{TingError, NOT_ASKED_PAST_DEADLINE};

fresh_not_ready_bound_case!(deadline_answer_at_bound_is_ting_not_ready,
    TingError::Other(NOT_ASKED_PAST_DEADLINE.into()), NOT_ASKED_PAST_DEADLINE, false);
