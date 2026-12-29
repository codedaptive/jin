use serde::Deserialize;
use std::collections::BTreeMap;

mod and_more;
#[cfg(test)]
mod and_more_tests;
mod bound_message;
#[cfg(test)]
mod bound_message_tests;
pub use self::{and_more::and_more, bound_message::bound_message};
mod fault_and_cause;
#[cfg(test)]
mod fault_and_cause_tests;
pub use fault_and_cause::fault_and_cause;
mod file_role;
mod file_roles;
mod file_roles_from_note_field;
#[cfg(test)]
mod file_roles_from_note_field_tests;
mod file_roles_note_field;
#[cfg(test)]
mod file_roles_note_field_tests;
mod file_roles_place;
#[cfg(test)]
mod file_roles_place_tests;
mod file_roles_role_of;
#[cfg(test)]
mod file_roles_role_of_tests;
pub use self::{file_role::FileRole, file_roles::FileRoles};
mod folders_between;
#[cfg(test)]
mod folders_between_tests;
pub use folders_between::folders_between;
mod own_root;
#[cfg(test)]
mod own_root_tests;
pub use own_root::own_root;
mod source_key;
#[cfg(test)]
mod source_key_tests;
pub use source_key::source_key;
mod runner_kinds;
#[cfg(test)]
mod runner_kinds_tests;
pub use runner_kinds::runner_kinds;
mod shown_reasons;
#[cfg(test)]
mod shown_reasons_tests;
pub use shown_reasons::shown_reasons;
mod passed_over;
pub use passed_over::PASSED_OVER;
mod home_var;
#[cfg(test)]
mod home_var_tests;
pub use home_var::home_var;
mod no_home;
#[cfg(test)]
mod no_home_tests;
mod outside_name;
#[cfg(test)]
mod outside_name_tests;
pub use outside_name::outside_name;
mod prune_not_done;
mod prune_not_done_prefix;
#[cfg(test)]
mod prune_not_done_tests;
mod push_prune_not_done;
#[cfg(test)]
mod push_prune_not_done_tests;
pub use self::{prune_not_done::prune_not_done, push_prune_not_done::push_prune_not_done};
mod duration;
#[cfg(test)]
mod duration_tests;
mod is_read_only_refusal;
#[cfg(test)]
mod is_read_only_refusal_tests;
mod limits;
mod limits_deserialize;
mod listing_settings;
mod lists;
mod no_temp_folder;
#[cfg(test)]
mod no_temp_folder_tests;
mod normal_path;
mod read_only_refusal;
#[cfg(test)]
mod read_only_refusal_tests;
mod target_key;
#[cfg(test)]
mod target_key_tests;
mod test_module;
mod test_root;
mod tool_fault;
#[cfg(test)]
mod tool_fault_tests;
mod zone_config;
pub use self::{
    duration::duration, limits::Limits, listing_settings::listing_settings,
    normal_path::{normal_path, path_join, path_within}, test_module::is_test_module_file,
    test_root::TestRoot, tool_fault::{ToolFault, NO_PROGRESS, NO_TEMP_FOLDER, READ_ONLY_REFUSAL, STORE_NOT_READY, STORE_NOT_READY_NOTHING_RUN, STORE_NOT_READY_NOT_KEPT},
    zone_config::ZoneConfig,
};

/// A runner: `kind` is `pytest`, `cargo` or `swift`; `roots` are the folders it discovers tests in (for cargo, each a
/// package; for swift, each a folder holding `Package.swift`); `program` is the interpreter for pytest (default
/// `python3`) or the `swift` driver (default: the one `xcrun --find swift` names, else `swift`).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunnerConfig {
    pub name: String,
    pub kind: String,
    #[serde(default)]
    pub roots: Vec<TestRoot>,
    #[serde(default)]
    pub program: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeedbackConfig {
    #[serde(default = "yes")]
    pub recommendations: bool,
    #[serde(default)]
    pub per_case: Vec<String>,
    #[serde(default)]
    pub programs: Vec<String>,
    #[serde(default)]
    pub interfaces: Vec<String>,
}

impl Default for FeedbackConfig {
    fn default() -> Self {
        FeedbackConfig {
            recommendations: true,
            per_case: Vec::new(),
            programs: Vec::new(),
            interfaces: Vec::new(),
        }
    }
}

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JinConfig {
    #[serde(default)]
    pub limits: Limits,
    #[serde(default, rename = "runner")]
    pub runners: Vec<RunnerConfig>,
    #[serde(default)]
    pub levels: Vec<String>,
    #[serde(default, rename = "zone")]
    pub zones: Vec<ZoneConfig>,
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
    /// `swift test --filter <id>`: `node` is `<file>::<id>`, the file the test is written in and the id `swift test list`
    /// gives it (`Module.Class/test`, `Module.function()`, `Module.Suite/function()`).
    Swift { node: String },
    /// Kind `test` or `unit`: `<binary of target> <name> --exact`; kind `doc`: `cargo test --doc -- --exact <name>`.
    Cargo { root: String, kind: String, target: String, name: String },
}

/// A test: its stable id (`<runner>:<node id>` for pytest, `<runner>:<file>::<swift id>` for swift,
/// `<runner>:<package>/<kind>/<target>::<name>` for cargo, so equal names in two targets or kinds never meet), its runner and how to run it.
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
            "swift" => {
                rest.split_once("::")?;
                TestKind::Swift { node: rest.to_string() }
            }
            _ => {
                let (path, name) = rest.split_once("::")?;
                let mut parts = path.rsplitn(3, '/');
                let (target, kind, root) = (parts.next()?, parts.next()?, parts.next()?);
                TestKind::Cargo { root: root.into(), kind: kind.into(), target: target.into(), name: name.into() }
            }
        };
        Some(TestCase { id: id.to_string(), runner: runner.name.clone(), kind })
    }

    pub fn file(&self) -> String {
        match &self.kind {
            TestKind::Pytest { node } | TestKind::Swift { node } => node.split("::").next().unwrap_or(node).to_string(),
            TestKind::Cargo { root, kind, target, .. } if kind == "test" => path_join(root, &format!("tests/{target}.rs")),
            TestKind::Cargo { root, .. } => path_join(root, "src"),
        }
    }
}
