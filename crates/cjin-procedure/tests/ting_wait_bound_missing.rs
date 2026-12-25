// codechi:test zit
mod stand_ins;
#[macro_use]
#[path = "stand_ins/bound_wait.rs"]
mod bound_wait;

use cjin_ting::{NotReady, TingError};
use stand_ins::Question;

bound_wait_case!(missing_at_bound_stops_before_any_test, ["b/src.py", "b/test_b.py"],
    "roots not listed: py:a, rs:a.", ["left_out_files", "files"], None,
    Some((Question::Fresh, TingError::NotReady(NotReady::Missing))));
