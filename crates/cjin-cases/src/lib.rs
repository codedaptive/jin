//! Runner declarations and stable test identities.
use serde::Deserialize;
use std::collections::BTreeMap;

/// A runner: `kind` is `pytest` or `cargo`; `roots` are the folders it discovers tests in (for cargo, each a
/// test-only package); `program` is the interpreter for pytest (default `python3`).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunnerConfig {
    pub name: String,
    pub kind: String,
    #[serde(default)]
    pub roots: Vec<String>,
    #[serde(default)]
    pub program: Option<String>,
}

/// Inefficient-test feedback settings (spec section 11). `recommendations` (default true): whether feedback carries
/// Jin's recommendation; the nature of the findings is always given. `max_depth` (default 3): the depth over which a
/// test gets the code slop warning. `programs`: crate names (globs) whose tests are end-to-end by design and get no
/// deep finding. `interfaces`: crate names (globs) the repository declares as interface crates; the recommendation
/// never names one.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeedbackConfig {
    #[serde(default = "yes")]
    pub recommendations: bool,
    #[serde(default = "three")]
    pub max_depth: usize,
    #[serde(default)]
    pub programs: Vec<String>,
    #[serde(default)]
    pub interfaces: Vec<String>,
    /// Repository-relative test files that need one process per case.
    #[serde(default)]
    pub per_case: Vec<String>,
}

impl Default for FeedbackConfig {
    fn default() -> Self {
        FeedbackConfig { recommendations: true, max_depth: 3, programs: Vec::new(), interfaces: Vec::new(), per_case: Vec::new() }
    }
}

fn yes() -> bool {
    true
}

fn three() -> usize {
    3
}

/// `[[runner]]` tables, and the declarations: `outside` (files outside the worktree a test may read, hashed), `caller_env` (variables a test sees, whose
/// values are rows), `tools` (programs tests run), `platforms` (test id prefix to the platforms it runs on) and `[feedback]`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JinConfig {
    #[serde(default, rename = "runner")]
    pub runners: Vec<RunnerConfig>,
    #[serde(default)]
    pub outside: Vec<String>,
    #[serde(default)]
    pub caller_env: Vec<String>,
    #[serde(default)]
    pub tools: Vec<String>,
    #[serde(default)]
    pub platforms: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    pub feedback: FeedbackConfig,
}

impl JinConfig {
    /// Looks up a configured runner by its name.
    pub fn runner(&self, name: &str) -> Option<&RunnerConfig> {
        self.runners.iter().find(|r| r.name == name)
    }
}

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
