use crate::internal_path::INTERNAL_PATH;
use crate::tool_fault::tool_fault;

pub(crate) fn config_fault(error: String) -> String {
    match error.strip_prefix("3:") {
        Some(cause) => tool_fault("old-config", "git mv jin.toml jin1.toml, then cjin init and cjin init --undeclared", cause),
        None if error.contains(": [limits] ") => tool_fault("bad-config", "that line fixed, then the same command", &error),
        None => tool_fault("internal", INTERNAL_PATH, &error),
    }
}
