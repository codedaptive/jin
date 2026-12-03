use std::path::PathBuf;

/// What the scrub takes out of a shared receipt's text: paths are written from `repo_root`, and the host name and
/// each of the caller's environment values of at least 8 characters are replaced whole. A host name under 8
/// characters is taken out only as a word of its own. The values of `USER`, `LOGNAME`, `HOME`, `USERNAME` and
/// `USERPROFILE` among `env_values` are taken out whatever their length (a short one as a whole word), unless they
/// hold no letter or digit.
#[derive(Clone, Debug)]
pub struct ScrubContext {
    pub repo_root: PathBuf,
    pub host_name: String,
    pub env_values: Vec<String>,
}
