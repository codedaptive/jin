use crate::CallStart;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum CallState {
    #[default]
    Untagged,
    Tagged(CallStart),
    Open(CallStart, i64),
    AgedOut(CallStart, i64),
}
