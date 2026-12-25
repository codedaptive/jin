#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallKind {
    Prove,
    Init,
    Forget,
}
