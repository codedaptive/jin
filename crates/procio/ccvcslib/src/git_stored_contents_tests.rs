use crate::{GitVcs, Vcs, VcsError};
use std::path::Path;

const ABSENT: &str = "/nonexistent-vcs-stored-contents";

fn stored_contents(ids: &[&str]) -> Result<Vec<Vec<u8>>, VcsError> {
    let ids: Vec<String> = ids.iter().map(|id| id.to_string()).collect();
    GitVcs::default().stored_contents(Path::new(ABSENT), &ids)
}

#[test]
fn stored_contents_answers_or_refuses_before_git_runs() {
    assert_eq!(stored_contents(&[]), Ok(vec![]));
    let id = "8baef1b4abc478178b004d62031cf7fe6db6f903";
    for ids in [vec!["not-hex"], vec!["HEAD"], vec!["--batch-all-objects"], vec![""], vec![id, "HEAD:README.md"], vec![id, "abc"]] {
        assert_eq!(stored_contents(&ids), Err(VcsError::Failed("not a revision id".into())), "{ids:?}");
    }
}
