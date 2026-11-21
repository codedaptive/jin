//! `Versions`: the tool versions a runner's receipt records.
//!
//! No sibling unit tests: a type alias holds no logic.

use std::collections::BTreeMap;

/// Tool name to version, from `ask(tool)`, that tool's version output or `None` when it could not be run.
pub(crate) type Versions = fn(ask: &dyn Fn(&str) -> Option<String>) -> BTreeMap<String, String>;
