use std::path::PathBuf;

/// What the scrub takes out of a shared receipt's text: paths are written from `repo_root`, and the host name and
/// each of the caller's environment values are replaced.
#[derive(Clone, Debug)]
pub struct ScrubContext {
    pub repo_root: PathBuf,
    pub host_name: String,
    pub env_values: Vec<String>,
}
