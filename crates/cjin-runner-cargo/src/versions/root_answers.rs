use cjin_runner::RunFault;

#[derive(Default)]
pub(crate) struct RootAnswers {
    pub(super) rustc: Option<Result<String, RunFault>>,
    pub(super) cargo: Option<Result<String, RunFault>>,
}
