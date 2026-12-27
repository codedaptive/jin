use cjin_runner::StopKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PruneStop {
    pub kind: StopKind,
    pub text: String,
}
