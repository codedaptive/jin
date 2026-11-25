//! Runner-facing writes to real git repositories.

use std::fs;
use std::path::PathBuf;
use ccvcslib::{GitVcs, Revision, RevisionEntryKind, Vcs, VcsError};
use crate::git_fixture::{commit_all, git_out};
use crate::test_repo::{git, init_repo, TempDir};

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
fn track_paths_with_kinds_records_each_kind_whatever_the_config() {
    let tmp = TempDir::new("track-kinds");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["config", "core.fileMode", "false"]);
    git(&repo, &["config", "core.symlinks", "false"]);
    // Every file plain, no exec bit, the link a file holding its target: git alone would record each as 100644.
    fs::write(repo.join("run.sh"), "#!/bin/sh\n").unwrap();
    fs::write(repo.join("link"), "target").unwrap();
    fs::write(repo.join("plain.txt"), "plain\n").unwrap();
    fs::create_dir(repo.join("sub")).unwrap();
    fs::write(repo.join("sub/f.txt"), "f\n").unwrap();
    let vcs = GitVcs::default();
    let top = [
        ("run.sh".to_string(), RevisionEntryKind::ExecutableFile),
        ("link".to_string(), RevisionEntryKind::Link),
        ("plain.txt".to_string(), RevisionEntryKind::File),
    ];
    assert_eq!(vcs.track_paths_with_kinds(&repo, &top), Ok(()));
    // From a subfolder the name is relative to it; the entry lands at sub/f.txt, with no top-level f.txt.
    assert_eq!(vcs.track_paths_with_kinds(&repo.join("sub"), &[("f.txt".into(), RevisionEntryKind::File)]), Ok(()));
    let listed: Vec<(PathBuf, RevisionEntryKind)> =
        vcs.tracked_entries(&repo).unwrap().into_iter().map(|entry| (entry.path, entry.kind)).collect();
    let expected = [
        ("README.md", RevisionEntryKind::File),
        ("link", RevisionEntryKind::Link),
        ("plain.txt", RevisionEntryKind::File),
        ("run.sh", RevisionEntryKind::ExecutableFile),
        ("src/deep/sub/leaf.ts", RevisionEntryKind::File),
        ("sub/f.txt", RevisionEntryKind::File),
    ];
    let expected: Vec<(PathBuf, RevisionEntryKind)> = expected.iter().map(|(p, k)| (PathBuf::from(p), *k)).collect();
    assert_eq!(listed, expected);
    // The blob of "target" (`printf target | git hash-object --stdin`).
    assert_eq!(git_out(&repo, &["ls-files", "-s", "link"]), "120000 1de565933b05f74c75ff9a6520af5f9f8a5a2f1d 0\tlink");
    // A real link to "target", added under core.symlinks=false, is stored as the same blob.
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("target", repo.join("real-link")).unwrap();
        assert_eq!(vcs.track_paths_with_kinds(&repo, &[("real-link".into(), RevisionEntryKind::Link)]), Ok(()));
        assert_eq!(
            git_out(&repo, &["ls-files", "-s", "real-link"]),
            "120000 1de565933b05f74c75ff9a6520af5f9f8a5a2f1d 0\treal-link",
        );
    }

    // A kind the index cannot hold is refused before anything is recorded with a kind: two.txt stays as add left it.
    fs::write(repo.join("two.txt"), "two\n").unwrap();
    fs::write(repo.join("other.txt"), "other\n").unwrap();
    let mismatch = [
        ("two.txt".to_string(), RevisionEntryKind::ExecutableFile),
        ("other.txt".to_string(), RevisionEntryKind::NestedRepository),
    ];
    assert!(matches!(vcs.track_paths_with_kinds(&repo, &mismatch), Err(VcsError::Failed(_))));
    assert_eq!(
        git_out(&repo, &["ls-files", "-s", "two.txt", "other.txt"]),
        "100644 e45c9c2666d44e0327c1f9c239a74c508336053e 0\tother.txt\n\
         100644 f719efd430d52bcfc8566a43b2eb655688d38871 0\ttwo.txt",
    );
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
