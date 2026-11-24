//! Revision bytes and working-tree added lines against real git.

use std::fs;
use ccvcslib::{AddedLines, GitVcs, LineRange, Revision, Vcs};
use crate::git_fixture::commit_all;
use crate::test_repo::{init_repo, TempDir};

#[test]
fn file_bytes_at_revision_preserves_bytes_and_resolves_paths_from_the_directory() {
    let tmp = TempDir::new("revision-bytes");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("src/binary"), b"\xff\0x\n").unwrap();
    let revision = Revision(commit_all(&repo, "binary"));
    let dir = repo.join("src");
    for (path, expected) in [("binary", Some(b"\xff\0x\n".to_vec())), ("README.md", None), ("-option", None)] {
        assert_eq!(GitVcs::default().file_bytes_at_revision(&dir, &revision, path), Ok(expected), "{path}");
    }
}

#[test]
fn added_lines_reports_ranges_and_limits_paths() {
    let tmp = TempDir::new("added-lines");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("src/edit"), "one\ntwo\nthree\nfour\nfive\n").unwrap();
    fs::write(repo.join("removed"), "one\ntwo\n").unwrap();
    fs::write(repo.join("src/deleted"), "gone\n").unwrap();
    let base = Revision(commit_all(&repo, "base"));
    fs::write(repo.join("src/edit"), "one\nTWO\nthree\nfour\nFIVE\nSIX\n").unwrap();
    fs::write(repo.join("removed"), "one\n").unwrap();
    fs::remove_file(repo.join("src/deleted")).unwrap();
    let edited = AddedLines { path: "src/edit".into(), lines: vec![LineRange { start: 2, end: 3 }, LineRange { start: 5, end: 7 }] };
    let removed = AddedLines { path: "removed".into(), lines: vec![] };
    for (paths, expected) in [(vec![], vec![removed, edited.clone()]), (vec!["edit".into()], vec![edited])] {
        assert_eq!(GitVcs::default().added_lines(&repo.join("src"), &base, &paths), Ok(expected), "{paths:?}");
    }
}
