//! A folder a runner discovers tests in.
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(try_from = "Written")]
pub struct TestRoot {
    pub path: String,
    pub failed: Option<String>,
}

/// The ways `jin.toml` may write a root: the folder alone, or a table, which is refused.
#[derive(Deserialize)]
#[serde(untagged)]
enum Written {
    Path(String),
    Table { path: String },
}

impl TryFrom<Written> for TestRoot {
    type Error = String;

    fn try_from(written: Written) -> Result<Self, String> {
        match written {
            Written::Path(path) => Ok(TestRoot { path: crate::normal_path(&path), failed: None }),
            Written::Table { path } => Err(format!(
                "a root is the folder alone: write {path:?}. A test declares its level in its file (codechi:test <level>)."
            )),
        }
    }
}

impl From<&str> for TestRoot {
    fn from(path: &str) -> Self {
        TestRoot { path: crate::normal_path(path), failed: None }
    }
}
