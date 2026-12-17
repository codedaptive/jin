/// One completeness note Ting gave with an answer: its kind (`unresolved`, `stale`, `cut-short` ...) and its words.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Note {
    pub kind: String,
    pub detail: String,
}

impl Note {
    /// Whether the answer cannot be used: Ting's index is incomplete, stale for a file it could not catch up, cut
    /// short, or its query did not run. Any other note leaves the answer usable.
    pub fn stops(&self) -> bool {
        matches!(self.kind.as_str(), "incomplete-index" | "stale" | "cut-short" | "not-run")
    }
}
