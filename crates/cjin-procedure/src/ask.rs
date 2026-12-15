//! What one `prove` asks for.

/// The level to prove up to; the one zone to limit it to; the revision the change is taken against where a node has
/// no receipt; `plan` (say what would run and why, run and write nothing); `full` (start at the repository node over
/// every zone, and run a test with no stored result too) and `because`, the reason a person gave for it.
#[derive(Debug, Clone, Default)]
pub struct Ask {
    pub level: String,
    pub zone: Option<String>,
    pub base: String,
    pub plan: bool,
    pub full: bool,
    pub because: String,
}
