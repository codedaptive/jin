/// `tn proven`'s options: the one commit it is asked about and how it answers.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ProvenArgs {
    /// The commit as written on the line (a hash, a branch, `HEAD`); resolving it is the seam's work.
    pub commit: String,
    pub json: bool,
    /// Count only sealed runs.
    pub sealed: bool,
    /// `--here`: count only receipts made on this machine's platform with its tool versions.
    pub here: bool,
    /// `--max-age <time>`, in milliseconds: a fresh check's receipt counts when no older than this.
    pub max_age_ms: Option<u64>,
    /// `--trust <ref>`: the ref whose validation/tensile.pub holds the trusted keys for signed checks; `None` means
    /// main.
    pub trust: Option<String>,
}
