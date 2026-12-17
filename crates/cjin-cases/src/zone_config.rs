//! A zone as `jin.toml` declares it.
use serde::Deserialize;

/// A `[[zone]]` table: the zone's name and the repository-relative folders or files it holds.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ZoneConfig {
    pub name: String,
    pub paths: Vec<String>,
}
