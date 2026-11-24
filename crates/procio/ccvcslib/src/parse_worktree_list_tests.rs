use std::path::PathBuf;

use crate::parse_worktree_list::parse_worktree_list;
use crate::{Revision, SiblingWorkingCopy};

#[test]
fn unit_a_parses_heads_and_preserves_printed_paths() {
    let input = "worktree relative/main\nHEAD  abc123  \nbranch refs/heads/main\n\nworktree /other tree\nHEAD def456\ndetached\n";
    assert_eq!(parse_worktree_list(input), vec![
        SiblingWorkingCopy { root: PathBuf::from("relative/main"), revision: Some(Revision("abc123".into())) },
        SiblingWorkingCopy { root: PathBuf::from("/other tree"), revision: Some(Revision("def456".into())) },
    ]);
}

#[test]
fn unit_a_bare_and_missing_or_empty_heads_have_no_revision() {
    let input = "worktree /bare\nHEAD abc\nbare\n\nworktree /missing\nbranch refs/heads/new\n\nworktree /empty\nHEAD  \n";
    assert_eq!(parse_worktree_list(input), vec![
        SiblingWorkingCopy { root: PathBuf::from("/bare"), revision: None },
        SiblingWorkingCopy { root: PathBuf::from("/missing"), revision: None },
        SiblingWorkingCopy { root: PathBuf::from("/empty"), revision: None },
    ]);
}

#[test]
fn unit_a_accepts_crlf_and_ignores_head_outside_a_block() {
    let input = "HEAD ignored\r\nworktree /one\r\nHEAD abc\r\n\r\nHEAD ignored\r\nworktree /two\r\nbare\r\n";
    assert_eq!(parse_worktree_list(input), vec![
        SiblingWorkingCopy { root: PathBuf::from("/one"), revision: Some(Revision("abc".into())) },
        SiblingWorkingCopy { root: PathBuf::from("/two"), revision: None },
    ]);
}
