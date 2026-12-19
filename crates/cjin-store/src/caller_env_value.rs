#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CallerEnvValue {
    Unset,
    Digest(String),
}
