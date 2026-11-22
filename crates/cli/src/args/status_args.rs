/// `tn status`'s options: the checks it selects and how it answers.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StatusArgs {
    /// Check ids or paths named on the line; empty selects every check.
    pub selectors: Vec<String>,
    pub json: bool,
    /// Select checks by this level label.
    pub level: Option<String>,
    /// `--here`: count only receipts made on this machine's platform with its tool versions.
    pub here: bool,
    /// `--max-age <time>`, in milliseconds: a fresh check's receipt counts when no older than this.
    pub max_age_ms: Option<u64>,
    /// `--trust <ref>`: the ref whose validation/tensile.pub holds the trusted keys for signed checks; `None` means
    /// main.
    pub trust: Option<String>,
}
