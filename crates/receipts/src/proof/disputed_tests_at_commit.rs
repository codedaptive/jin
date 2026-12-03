use std::path::Path;

use ccvcslib::{GitVcs, Revision, Vcs};
use checks::RepoReader;

use super::CommitReader;
use crate::{check_folder_candidates, disputed_tests, test_list_name, Dispute, FullReceipt};

/// The tests `dispute` is about (`disputed_tests`), read from `commit` alone: each passing receipt's (`proven` or
/// `flaky`) names from its test list there (`test_list_name`), and, when it skipped tests, its skipped names from its
/// own `<id>.json` there, each file from the first of the check's folders that holds it (hashed, else legacy:
/// `check_folder_candidates`).
/// Everything is read through the commit's tree, listed once; no store and no checkout are touched.
///
/// `commit` is an object id, as the proof gives it (`CommitProof::commit`): `files_at_revision` refuses a name such as
/// `HEAD`. A list there that is not UTF-8 gives nothing, and a file that cannot be read counts as not found: a
/// directory or gitlink at the path reads as not found. A git error, a list in none of the folders, or, for a receipt
/// that skipped tests, a missing `<id>.json` or one that does not parse, gives that receipt nothing; a receipt that
/// skipped none never reads its file. The receipt file is read only for its skipped names: its id is not checked
/// against the file name.
pub fn disputed_tests_at_commit(repo: &Path, commit: &str, dispute: &Dispute) -> Vec<String> {
    let tree = GitVcs::default().files_at_revision(repo, &Revision(commit.to_owned())).unwrap_or_default();
    let reader = CommitReader { repo, tree: &tree, read: Default::default() };
    disputed_tests(
        dispute,
        |r| {
            let list = check_file(&reader, &r.check.id, &test_list_name(&r.tests.list))?;
            Some(String::from_utf8(list).ok()?.lines().map(str::to_owned).collect())
        },
        |r| {
            let bytes = check_file(&reader, &r.check.id, &format!("{}.json", r.id))?;
            serde_json::from_slice::<FullReceipt>(&bytes).ok().map(|full| full.skipped_tests)
        },
    )
}

/// The file `name` of check `check_id` in the commit, from the first of the check's folders in receipts' read order
/// (`check_folder_candidates`) that holds it; a read error counts as not found.
fn check_file(reader: &CommitReader<'_>, check_id: &str, name: &str) -> Option<Vec<u8>> {
    check_folder_candidates(check_id).into_iter().find_map(|folder| reader.read_file(&format!("{folder}/{name}")).ok())
}
