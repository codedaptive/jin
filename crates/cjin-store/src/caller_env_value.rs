use std::collections::BTreeMap;

pub const UNSET: &str = "unset";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CallerEnvValue {
    Unset,
    Digest(String),
}

pub type CallerEnv = BTreeMap<String, CallerEnvValue>;
