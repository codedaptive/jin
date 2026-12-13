//! A test's id and how to run it.

use crate::config::RunnerConfig;

/// How a test is run alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TestKind {
    /// `pytest <node>`.
    Pytest { node: String },
    /// `<binary of target in package root> --exact <name>`.
    Cargo { root: String, target: String, name: String },
}

/// A test: its stable id (`<runner>:<node id>` for pytest, `<runner>:<package>/<target>::<name>` for cargo),
/// its runner and how to run it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestCase {
    pub id: String,
    pub runner: String,
    pub kind: TestKind,
}

impl TestCase {
    /// The case for stored id `id` of `runner`, or None when the id is not that runner's.
    pub fn parse(id: &str, runner: &RunnerConfig) -> Option<TestCase> {
        let rest = id.strip_prefix(&format!("{}:", runner.name))?;
        let kind = match runner.kind.as_str() {
            "pytest" => TestKind::Pytest { node: rest.to_string() },
            _ => {
                let (path, name) = rest.split_once("::")?;
                let (root, target) = path.rsplit_once('/')?;
                TestKind::Cargo { root: root.to_string(), target: target.to_string(), name: name.to_string() }
            }
        };
        Some(TestCase { id: id.to_string(), runner: runner.name.clone(), kind })
    }

    /// The file the test is written in, for messages (the node id's file; the package for cargo).
    pub fn file(&self) -> String {
        match &self.kind {
            TestKind::Pytest { node } => node.split("::").next().unwrap_or(node).to_string(),
            TestKind::Cargo { root, target, .. } => format!("{root}/tests/{target}.rs"),
        }
    }
}
