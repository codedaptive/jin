//! `InputState`: the state of one input a check reads from outside the repository (spec s8).

/// The state of one outside input, as `outside_state` reads it from disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputState {
    /// A file: the digest of its content and exec bit, as `receipts::bytes_digest` gives it.
    File { digest: String },
    /// A plain folder: the digest of the entries under it, as `tree_digest` gives it; for a jj workspace with no
    /// `.git`, the entries its `.gitignore` files do not ignore, plus every file jj's `@` holds; for a declared entry
    /// of any type (a file, a link or a folder) that is `.jj`, under a `.jj` or resolving into one, the digest of no
    /// entries. In all of them a `.jj` entry of any type is never read, and a checkout or git store inside counts by
    /// its commit (a checkout with its changes too).
    Folder { digest: String },
    /// A folder that is the top of its own repository, or a git store (a bare repository, a jj workspace's store): the
    /// commit it is on (empty when it has none) and the SHA-256 of its changes not yet committed (the SHA-256 of no
    /// bytes for a store, which has no changes).
    Checkout { commit: String, changes_digest: String },
    /// Nothing at the declared path, or a link that leads nowhere.
    Absent,
}
