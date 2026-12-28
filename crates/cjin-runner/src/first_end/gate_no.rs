use crate::StopKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateNo {
    Store,
    End(StopKind),
}
