use ccvcslib::{GitVcs, Revision, Vcs};
use receipts::{check_folder_candidates, check_folder_name, read_test_list, test_list_hash, test_list_name};
use tempfile::TempDir;

use crate::git_support::{commit, git, write};

#[test]
fn check_folder_candidates_read_committed_lists_in_receipts_order() {
    let repo = TempDir::new().unwrap();
    let root = repo.path();
    git(root, &["init"]);
    let id = "cargo test";
    let hash = test_list_hash(&["suite::legacy".to_owned()]);
    let name = test_list_name(&hash);
    let raw = "validation/tensile/cargo test".to_owned();
    let hashed = format!("validation/tensile/{}", check_folder_name(id));

    for (folder, text, expected) in [
        (&raw, "suite::legacy\n", "suite::legacy"),
        (&hashed, "suite::hashed\n", "suite::hashed"),
    ] {
        write(root, &format!("{folder}/{name}"), text);
        commit(root, "add test list");
        let revision = Revision(git(root, &["rev-parse", "HEAD"]));
        let found = check_folder_candidates(id).into_iter().find_map(|candidate| {
            GitVcs::default().file_bytes_at_revision(root, &revision, &format!("{candidate}/{name}")).ok().flatten()
        });
        assert_eq!(found.as_deref(), Some(text.as_bytes()));
        assert_eq!(read_test_list(root, id, &hash), Some(vec![expected.to_owned()]));
    }
}
