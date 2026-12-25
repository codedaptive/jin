// codechi:test zit
mod stand_ins;
#[macro_use]
#[path = "stand_ins/bound_wait.rs"]
mod bound_wait;

use cjin_ting::{NotReady, TingError};
use stand_ins::Question;

bound_wait_case!(bound_wait_without_left_out_files, [] as [&str; 0],
    "roots not listed: py:a, rs:a.", ["left_out_files"], None,
    Some((Question::Fresh, TingError::NotReady(NotReady::Stale("a/src.py".into())))));
