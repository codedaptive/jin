// codechi:test zit
mod stand_ins;
#[macro_use]
#[path = "stand_ins/bound_after_last_run.rs"]
mod bound_after_last_run;

bound_after_last_run_case!(failed_last_run_finishes_normally_after_bound, "fail", 1, false);
