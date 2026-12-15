//! A folder a runner discovers tests in, and the level of its tests.
use serde::Deserialize;

/// A test root: its folder, and its level when `jin.toml` gives one (one word, such as `zut`). `jin.toml` writes a
/// root in `roots` as the folder alone, which has no level, or as `{ path = "<folder>", level = "<word>" }`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(from = "Written")]
pub struct TestRoot {
    pub path: String,
    pub level: Option<String>,
}

/// The two ways `jin.toml` writes a root.
#[derive(Deserialize)]
#[serde(untagged)]
enum Written {
    Path(String),
    Table(Table),
}

/// A root written as a table: its folder and its level, both required.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    path: String,
    level: String,
}

impl From<Written> for TestRoot {
    fn from(written: Written) -> Self {
        match written {
            Written::Path(path) => TestRoot { path, level: None },
            Written::Table(Table { path, level }) => TestRoot { path, level: Some(level) },
        }
    }
}

impl From<&str> for TestRoot {
    /// A root with no level.
    fn from(path: &str) -> Self {
        TestRoot { path: path.to_string(), level: None }
    }
}
