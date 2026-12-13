//! A test's id and how to run it.

use crate::config::RunnerConfig;

/// How a test is run alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TestKind {
    /// `pytest <node>`.
    Pytest { node: String },
    /// Kind `test` or `unit`: `<binary of target> <name> --exact`; kind `doc`: `cargo test --doc -- --exact <name>`.
    Cargo { root: String, kind: String, target: String, name: String },
}

/// A test: its stable id (`<runner>:<node id>` for pytest, `<runner>:<package>/<kind>/<target>::<name>` for
/// cargo, so equal names in two targets or kinds never meet), its runner and how to run it.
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
                let mut parts = path.rsplitn(3, '/');
                let (target, kind, root) = (parts.next()?, parts.next()?, parts.next()?);
                TestKind::Cargo { root: root.into(), kind: kind.into(), target: target.into(), name: name.into() }
            }
        };
        Some(TestCase { id: id.to_string(), runner: runner.name.clone(), kind })
    }

    /// The file the test is written in, for messages (the node id's file; the package for cargo).
    pub fn file(&self) -> String {
        match &self.kind {
            TestKind::Pytest { node } => node.split("::").next().unwrap_or(node).to_string(),
            TestKind::Cargo { root, kind, target, .. } if kind == "test" => format!("{root}/tests/{target}.rs"),
            TestKind::Cargo { root, .. } => format!("{root}/src"),
        }
    }
}
