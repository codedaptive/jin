use crate::{stop_kind_now::stop_kind_now, unborn_answer::unborn_answer};
use cjin_runner::RunFault;
use std::path::Path;

pub(crate) fn unborn(top: &Path) -> Result<bool, RunFault> {
    let args = ["rev-parse", "--verify", "--quiet", "--end-of-options", "HEAD"];
    let run = cjin_runner::git_call(top, &args, None)?;
    unborn_answer(
        &format!("git {}", args.join(" ")),
        stop_kind_now(cjin_runner::stop_requested(), cjin_runner::run_ended_by(true)),
        run.status.code(),
        &run.stderr,
    )
}
