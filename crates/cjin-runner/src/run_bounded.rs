use crate::Ended;

pub fn run_bounded(cmd: &procio::Cmd) -> Result<Ended, String> {
    crate::run_judged::run_judged(cmd, crate::Judge::Build)
}
