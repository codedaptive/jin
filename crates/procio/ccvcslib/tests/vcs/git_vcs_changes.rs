//! `GitVcs` against real git, the questions blast and orphans ask (S-121): the revision a name refers to (1), the
//! changes since a revision or in the last one (2), whether tracked content differs from the checked-out revision
//! (3) and the common ancestor with the checked-out revision (9). Expected answers come from plain git on the same
//! fixture (`init_repo`: README.md and src/deep/sub/leaf.ts) or are written out by hand.

use std::fs;
use std::path::Path;
use std::process::Command;

use crate::test_repo::{git, init_repo, TempDir};
use ccvcslib::{ChangeKind, ChangedPath, Changes, ChangesSince, GitVcs, Revision, Vcs, VcsError};

use crate::git_fixture::{commit_all, git_out};

fn changed(path: &str, kind: ChangeKind) -> ChangedPath {
    ChangedPath { path: path.into(), kind }
}

fn head(repo: &Path) -> Revision {
    Revision(git_out(repo, &["rev-parse", "HEAD"]))
}

fn since(revision: &Revision) -> ChangesSince {
    ChangesSince::Revision(revision.clone())
}

#[test]
fn resolve_revision_names_the_commit_of_a_branch_tag_head_or_id() {
    let tmp = TempDir::new("vcs-resolve");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["branch", "feature"]);
    git(&repo, &["tag", "-a", "v1", "-m", "v1"]);
    let id = git_out(&repo, &["rev-parse", "HEAD"]);
    for name in ["feature", "v1", "HEAD", id.as_str()] {
        let expected = git_out(&repo, &["rev-parse", &format!("{name}^{{commit}}")]);
        assert_eq!(GitVcs::default().resolve_revision(&repo, name), Ok(Some(Revision(expected))), "{name}");
    }
}

#[test]
fn resolve_revision_is_none_for_an_unknown_or_option_like_name() {
    let tmp = TempDir::new("vcs-resolve-none");
    let repo = init_repo(&tmp.join("repo"));
    let out = tmp.join("out");
    assert_eq!(GitVcs::default().resolve_revision(&repo, "no-such-branch"), Ok(None));
    for name in [format!("--output={}", out.display()), "-h".to_string()] {
        assert_eq!(GitVcs::default().resolve_revision(&repo, &name), Ok(None), "{name}");
    }
    assert!(!out.exists(), "an option-like name never reaches git");
    assert_eq!(GitVcs::default().resolve_revision(&tmp.path, "HEAD"), Err(VcsError::NotAWorkingCopy));
}

#[test]
fn common_ancestor_is_where_a_branch_was_cut() {
    let tmp = TempDir::new("vcs-ancestor");
    let repo = init_repo(&tmp.join("repo"));
    let cut = head(&repo);
    git(&repo, &["checkout", "-q", "-b", "side"]);
    fs::write(repo.join("side.ts"), "s\n").unwrap();
    commit_all(&repo, "side");
    git(&repo, &["checkout", "-q", "-"]);
    fs::write(repo.join("main.ts"), "m\n").unwrap();
    commit_all(&repo, "main");
    assert_eq!(GitVcs::default().common_ancestor(&repo, "side"), Ok(Some(cut)));
    for name in ["--all", "-h"] {
        assert_eq!(GitVcs::default().common_ancestor(&repo, name), Ok(None), "{name}");
    }
    assert!(matches!(GitVcs::default().common_ancestor(&repo, "no-such-branch"), Err(VcsError::Failed(_))));
}

#[test]
fn common_ancestor_is_none_without_shared_history() {
    let tmp = TempDir::new("vcs-ancestor-orphan");
    let repo = init_repo(&tmp.join("repo"));
    let first_branch = git_out(&repo, &["rev-parse", "--abbrev-ref", "HEAD"]);
    git(&repo, &["checkout", "-q", "--orphan", "other"]);
    git(&repo, &["rm", "-rfq", "."]);
    fs::write(repo.join("other.ts"), "o\n").unwrap();
    commit_all(&repo, "other root");
    assert_eq!(GitVcs::default().common_ancestor(&repo, &first_branch), Ok(None));
}

#[test]
fn changes_since_refuses_anything_but_a_revision_id() {
    let tmp = TempDir::new("vcs-changes-id");
    let repo = init_repo(&tmp.join("repo"));
    for name in ["HEAD", "--all"] {
        assert_eq!(
            GitVcs::default().changes(&repo, &since(&Revision(name.into()))),
            Err(VcsError::Failed("not a revision id".into())),
            "{name}"
        );
    }
}

#[test]
fn changes_since_a_revision_reach_the_working_tree_but_not_untracked_files() {
    let tmp = TempDir::new("vcs-changes-tree");
    let repo = init_repo(&tmp.join("repo"));
    let base = head(&repo);
    fs::write(repo.join("committed.ts"), "c\n").unwrap();
    commit_all(&repo, "committed");
    fs::write(repo.join("staged.ts"), "s\n").unwrap();
    git(&repo, &["add", "staged.ts"]);
    fs::write(repo.join("README.md"), "# unstaged\n").unwrap();
    fs::write(repo.join("untracked.ts"), "u\n").unwrap();
    let found = GitVcs::default().changes(&repo, &since(&base)).unwrap().unwrap();
    assert_eq!(
        found.paths,
        [
            changed("README.md", ChangeKind::Changed),
            changed("committed.ts", ChangeKind::Added),
            changed("staged.ts", ChangeKind::Added),
        ]
    );
}

#[test]
fn changes_report_a_move_as_renamed_from_the_old_path() {
    let tmp = TempDir::new("vcs-changes-rename");
    let repo = init_repo(&tmp.join("repo"));
    let base = head(&repo);
    git(&repo, &["mv", "src/deep/sub/leaf.ts", "src/moved.ts"]);
    let found = GitVcs::default().changes(&repo, &since(&base)).unwrap().unwrap();
    assert_eq!(found.paths, [changed("src/moved.ts", ChangeKind::Renamed { from: "src/deep/sub/leaf.ts".into() })]);
}

#[test]
fn changes_patch_has_no_context_lines() {
    let tmp = TempDir::new("vcs-changes-patch");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("README.md"), "one\ntwo\nthree\n").unwrap();
    let base = Revision(commit_all(&repo, "three lines"));
    fs::write(repo.join("README.md"), "ONE\ntwo\nthree\n").unwrap();
    let patch = GitVcs::default().changes(&repo, &since(&base)).unwrap().unwrap().patch.unwrap();
    assert!(patch.contains("+++ b/README.md"), "{patch}");
    let hunk = &patch[patch.find("@@ -1 +1 @@").expect("a one-line hunk")..];
    assert_eq!(hunk.lines().skip(1).collect::<Vec<_>>(), ["-one", "+ONE"], "{patch}");
}

#[test]
fn changes_asked_from_a_subfolder_are_relative_to_it_and_stay_inside_it() {
    let tmp = TempDir::new("vcs-changes-sub");
    let repo = init_repo(&tmp.join("repo"));
    let base = head(&repo);
    fs::write(repo.join("README.md"), "# edited\n").unwrap();
    fs::write(repo.join("src/deep/sub/leaf.ts"), "export const leaf = 2;\n").unwrap();
    let found = GitVcs::default().changes(&repo.join("src"), &since(&base)).unwrap().unwrap();
    assert_eq!(found.paths, [changed("deep/sub/leaf.ts", ChangeKind::Changed)]);
    let patch = found.patch.unwrap();
    assert!(patch.contains("+++ b/deep/sub/leaf.ts"), "{patch}");
    assert!(!patch.contains("README"), "{patch}");
}

#[test]
fn changes_with_nothing_changed_are_empty_with_an_empty_patch() {
    let tmp = TempDir::new("vcs-changes-none");
    let repo = init_repo(&tmp.join("repo"));
    let base = head(&repo);
    assert_eq!(
        GitVcs::default().changes(&repo, &since(&base)),
        Ok(Some(Changes { paths: vec![], patch: Some(String::new()) }))
    );
}

#[test]
fn changes_keep_the_paths_with_no_patch_when_only_the_patch_pass_fails() {
    let tmp = TempDir::new("vcs-changes-no-patch");
    let repo = init_repo(&tmp.join("repo"));
    let base = head(&repo);
    // A deleted file's status line needs only the ids git already has; its patch must read the old content. With
    // that blob gone, the patch pass alone fails.
    let blob = git_out(&repo, &["rev-parse", &format!("{}:README.md", base.0)]);
    let object = repo.join(".git/objects").join(&blob[..2]).join(&blob[2..]);
    let mut writable = fs::metadata(&object).unwrap().permissions();
    // Git writes objects read-only; the object in this throwaway repository is made writable only so it can be
    // removed just below, so the lint's world-writable warning does not apply.
    #[allow(clippy::permissions_set_readonly_false)]
    writable.set_readonly(false);
    fs::set_permissions(&object, writable).unwrap();
    fs::remove_file(object).unwrap();
    fs::remove_file(repo.join("README.md")).unwrap();
    let plain_git =
        |args: &[&str]| Command::new("git").args(args).current_dir(&repo).output().unwrap().status.success();
    assert!(plain_git(&["diff", "--name-status", &base.0, "--"]), "the status pass still succeeds");
    assert!(!plain_git(&["diff", &base.0, "--"]), "the patch pass fails");
    assert_eq!(
        GitVcs::default().changes(&repo, &since(&base)),
        Ok(Some(Changes { paths: vec![changed("README.md", ChangeKind::Deleted)], patch: None }))
    );
}

#[test]
fn changes_in_the_last_revision_are_its_own_and_none_without_a_parent() {
    let tmp = TempDir::new("vcs-changes-last");
    let repo = init_repo(&tmp.join("repo"));
    assert_eq!(GitVcs::default().changes(&repo, &ChangesSince::LastRevision), Ok(None), "single commit");
    fs::write(repo.join("second.ts"), "2\n").unwrap();
    commit_all(&repo, "second");
    fs::write(repo.join("README.md"), "# after the last commit\n").unwrap();
    let found = GitVcs::default().changes(&repo, &ChangesSince::LastRevision).unwrap().unwrap();
    assert_eq!(found.paths, [changed("second.ts", ChangeKind::Added)]);
    let patch = found.patch.unwrap();
    assert!(patch.contains("+++ b/second.ts"), "{patch}");
    assert!(!patch.contains("README"), "{patch}");
}

#[test]
fn tracked_changes_see_staged_and_unstaged_edits_below_the_folder_only() {
    let tmp = TempDir::new("vcs-tracked");
    let repo = init_repo(&tmp.join("repo"));
    let tracked = |dir: &Path| GitVcs::default().tracked_changes(dir);
    assert_eq!(tracked(&repo), Ok(false), "clean");
    fs::write(repo.join("untracked.ts"), "u\n").unwrap();
    assert_eq!(tracked(&repo), Ok(false), "only an untracked file");
    fs::write(repo.join("README.md"), "# edited\n").unwrap();
    assert_eq!(tracked(&repo), Ok(true), "unstaged edit");
    assert_eq!(tracked(&repo.join("src")), Ok(false), "the edit is outside src/");
    git(&repo, &["add", "README.md"]);
    assert_eq!(tracked(&repo), Ok(true), "staged edit only");
    commit_all(&repo, "edit");
    assert_eq!(tracked(&repo), Ok(false), "committed");
}
