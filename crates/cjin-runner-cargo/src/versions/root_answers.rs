use cjin_runner::StepFault;

#[derive(Default)]
pub(crate) struct RootAnswers {
    pub(super) rustc: Option<Result<String, StepFault>>,
    pub(super) cargo: Option<Result<String, StepFault>>,
}
