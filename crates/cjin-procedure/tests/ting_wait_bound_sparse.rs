// codechi:test zit
mod stand_ins;
#[macro_use]
#[path = "stand_ins/bound_wait.rs"]
mod bound_wait;

use cjin_ting::{NotReady, TingError};
use stand_ins::Question;

bound_wait_case!(bound_omits_roots_in_left_out_folder, ["b/src.py", "b/test_b.py"],
    "roots not listed: py:a, rs:a.", ["left_out_files", "files"], None,
    Some((Question::Fresh, TingError::NotReady(NotReady::Stale("a/src.py".into())))));
