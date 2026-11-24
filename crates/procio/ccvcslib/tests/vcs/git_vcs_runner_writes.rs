//! Runner-facing writes to real git repositories.

use std::fs;
use ccvcslib::{GitVcs, Revision, Vcs, VcsError};
use crate::git_fixture::{commit_all, git_out};
use crate::test_repo::{init_repo, TempDir};

#[test]
fn make_repository_initializes_the_existing_folder() {
    let tmp = TempDir::new("make-repository");
    assert_eq!(GitVcs::default().make_repository(&tmp.path), Ok(()));
    assert_eq!(git_out(&tmp.path, &["rev-parse", "--git-dir"]), ".git");
}

#[test]
fn record_nested_repository_stages_a_pin_without_a_folder() {
    let tmp = TempDir::new("record-nested");
    let repo = init_repo(&tmp.join("repo"));
    let nested = init_repo(&tmp.join("nested"));
    let id = git_out(&nested, &["rev-parse", "HEAD"]);
    assert_eq!(
        GitVcs::default().record_nested_repository(&repo, "vendor/nested", &Revision(id.clone())),
        Ok(()),
    );
    assert!(!repo.join("vendor/nested").exists());
    assert_eq!(git_out(&repo, &["ls-files", "-s", "--", "vendor/nested"]), format!("160000 {id} 0\tvendor/nested"));
}

#[test]
fn track_paths_adds_literal_names_and_overrides_ignore() {
    let tmp = TempDir::new("track-literal");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join(".gitignore"), "ignored.log\n").unwrap();
    commit_all(&repo, "ignore");
    for name in ["[id].tsx", "a*b", "ignored.log", "i.tsx", "ab", "axb"] {
        fs::write(repo.join(name), "content\n").unwrap();
    }
    let vcs = GitVcs::default();
    let paths = vec!["[id].tsx".into(), "a*b".into(), "ignored.log".into()];
    assert_eq!(vcs.track_paths(&repo, &paths), Ok(()));
    assert_eq!(git_out(&repo, &["diff", "--cached", "--name-only"]), "[id].tsx\na*b\nignored.log");
    let before = git_out(&repo, &["ls-files", "-s"]);
    assert_eq!(vcs.track_paths(&repo, &[]), Ok(()));
    assert_eq!(git_out(&repo, &["ls-files", "-s"]), before);
}

#[test]
fn copy_repository_at_checks_out_an_independent_detached_revision() {
    let tmp = TempDir::new("copy-repository");
    let repo = init_repo(&tmp.join("repo"));
    let revision = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    fs::write(repo.join("later"), "later\n").unwrap();
    commit_all(&repo, "later");
    fs::write(repo.join("untracked"), "untracked\n").unwrap();
    let into = tmp.join("copy");
    assert_eq!(GitVcs::default().copy_repository_at(&repo, &revision, &into), Ok(()));
    assert_eq!(fs::read(into.join("README.md")).unwrap(), b"# fixture\n");
    assert_eq!(fs::read(into.join("src/deep/sub/leaf.ts")).unwrap(), b"export const leaf = 1;\n");
    assert!(!into.join("later").exists());
    assert!(!into.join("untracked").exists());
    assert_eq!(git_out(&into, &["rev-parse", "HEAD"]), revision.0);
    assert_eq!(git_out(&into, &["rev-parse", "--abbrev-ref", "HEAD"]), "HEAD");
    assert!(!into.join(".git/objects/info/alternates").exists());
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let object = format!(".git/objects/{}/{}", &revision.0[..2], &revision.0[2..]);
        assert_ne!(fs::metadata(repo.join(&object)).unwrap().ino(), fs::metadata(into.join(&object)).unwrap().ino());
    }

    let existing = tmp.join("existing");
    fs::create_dir(&existing).unwrap();
    fs::write(existing.join("keep"), "untouched").unwrap();
    assert!(matches!(GitVcs::default().copy_repository_at(&repo, &revision, &existing), Err(VcsError::Failed(_))));
    assert_eq!(fs::read_dir(&existing).unwrap().count(), 1);
    assert_eq!(fs::read(existing.join("keep")).unwrap(), b"untouched");
}
