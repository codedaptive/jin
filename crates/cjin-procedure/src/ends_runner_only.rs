use cjin_runner::FatalReach;

pub(crate) fn ends_runner_only(line: &str) -> bool {
    !line.starts_with(crate::wide_reason::TING) && FatalReach::of(line) == FatalReach::Runner
}
