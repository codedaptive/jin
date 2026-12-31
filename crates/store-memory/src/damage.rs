#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Damage {
    SetGone { test: String, key: String },
    RowGone { test: String, key: String },
    Unreadable { id: String, reason: String },
    IdUnreadable { id: String },
}
