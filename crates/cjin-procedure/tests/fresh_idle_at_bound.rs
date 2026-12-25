// codechi:test zit
mod stand_ins;
#[macro_use]
#[path = "stand_ins/fresh_not_ready_bound.rs"]
mod fresh_not_ready_bound;

use cjin_ting::{NotReady, TingError};

fresh_not_ready_bound_case!(idle_incomplete_at_bound_is_ting_not_ready,
    TingError::NotReady(NotReady::Incomplete("index state partial".into())),
    "Ting's index is incomplete: index state partial", false);
