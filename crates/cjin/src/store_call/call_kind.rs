#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CallKind {
    RunsTests,
    Init,
    Show,
    Proven,
    Forget,
    TestsFor,
}
