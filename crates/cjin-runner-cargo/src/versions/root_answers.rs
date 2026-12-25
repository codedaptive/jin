#[derive(Default)]
pub(crate) struct RootAnswers {
    pub(super) rustc: Option<Result<String, String>>,
    pub(super) cargo: Option<Result<String, String>>,
}
