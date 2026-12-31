use crate::{Ended, MetFault};

pub fn run_bounded(cmd: &procio::Cmd) -> Result<Ended, MetFault> {
    crate::run_judged::run_judged(cmd, crate::Judge::Build)
}
