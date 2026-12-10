//! SeamError: why the lower crates, or git, could not answer a verb.
use crate::report::Problem;

/// What stopped a verb before any check had an answer.
#[derive(Debug, Clone, PartialEq)]
pub enum SeamError {
    /// The folder is not inside a git repository, and no jj workspace lies on the way up from it.
    NotGitRepo,
    /// The folder is in a jj workspace with no `.git` of its own (not colocated), so it is refused even inside
    /// another repository's folder.
    NotColocatedJj,
    /// The named commit does not resolve.
    CommitUnresolved(String),
    /// No jin.toml is tracked in the repository. `untracked` names the untracked, not-ignored check files at the
    /// repository's top or at or under the folder asked, repository-relative and sorted (empty: there are none).
    /// `ran_in` is the folder ccjin ran in, from the repository's top and '/'-separated ("" at the top).
    NoCheckFile { untracked: Vec<String>, ran_in: String },
    /// The named commit (as resolved, full hex) holds no jin.toml: it has nothing to prove.
    NoCheckFileAt(String),
    /// `ccjin reproduce <receipt>` with no `--at`: the receipt's own commit (full hex) holds no jin.toml, and HEAD's
    /// tree holds one, so the receipt can be reproduced at HEAD (spec s14).
    NoCheckFileAtReceipt(String),
    /// The check files have problems, each at its place.
    Problems(Vec<Problem>),
    /// Files the verb could not check, each as a problem, so it could not finish (exit 5): check files ccjin could
    /// not check (a left-out one it cannot read, or one missing from disk when the folder's absent paths cannot be
    /// listed), and receipt files under validation/jin/ it could not read: for `ccjin checks`, files on disk; for
    /// `ccjin proven`, a receipt the commit read reports as unreadable (`ReceiptFileError::Io`, which no commit read
    /// produces yet). When a check file could not be checked, the verbs that stop on the absent-path
    /// listing answer `Problems` first if the check files read have problems (exit 2), else `NotAvailable` jj in a
    /// jj folder whose jj is missing.
    Unreadable(Vec<Problem>),
    /// `ccjin show` of a declared check whose folder under validation/jin/ holds files that are not receipts (spec s6,
    /// s7), each as a problem naming the file: the check is unproven (exit 6).
    NotReceipts(Vec<Problem>),
    /// A program ccjin needs (`tool`) is not installed: the verb cannot finish (exit 3). In a jj folder (its top
    /// holds `.jj`) where jj is not found, every verb that stops on the folder's absent-path listing answers this with
    /// `tool` jj.
    NotAvailable { tool: String },
    /// `ccjin reproduce` has nothing to run again (a usage error): no receipt of that id, a receipt that names no
    /// commit when `--at` is not given, no check of that id at the commit, or arguments of neither form.
    /// `what` says which; `fix` is the next step.
    CannotReproduce { what: String, fix: String },
    /// `ccjin init`: the checks crate could not propose a check file from the build files (an unresolved
    /// `checks::CoverError`). The text is that error's message, which names the file or member and gives its fix.
    NoProposal(String),
    /// `ccjin run` and `ccjin learn`: every path a selected check takes in (by `checks::in_cover`, less what its
    /// `ignore` takes out unless `also` names it; its own check file, or under `validation/jin/`) that the
    /// folder's sparse patterns leave out, sorted and each once, with the sorted ids of the checks taking it in, so
    /// nothing runs (spec s7, s8). A folder whose tracked paths are all such paths
    /// is one entry, the folder's name, with its paths' ids. `fix` is the one next step that brings them all in.
    LeftOut { paths: Vec<(String, Vec<String>)>, fix: String },
    /// A program ccjin ran failed in a way that says nothing about the checks; the text says how.
    Broke(String),
}
