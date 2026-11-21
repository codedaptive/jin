/// One record of `git ls-tree -r`: a file, link or submodule as a commit's tree holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TreeEntry {
    /// git's six-digit octal mode: `100644`, `100755`, `120000` or `160000`.
    pub mode: String,
    /// The blob's id, or the submodule's commit for a gitlink.
    pub oid: String,
    /// Repo-relative, `/`-separated.
    pub path: String,
}
