use crate::BaseSource;

#[derive(Debug, Clone, Default)]
pub struct Ask {
    pub level: String,
    pub zone: Option<String>,
    pub base: String,
    pub source: BaseSource,
    pub include_ignored: bool,
    pub plan: bool,
    pub full: bool,
    pub because: String,
    pub jobs: usize,
}
