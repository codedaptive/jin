use cjin_runner::StopKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LaunchEnd {
    Stopped(StopKind),
    PassedOver,
}
