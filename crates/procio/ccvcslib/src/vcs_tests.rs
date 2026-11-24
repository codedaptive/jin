use crate::{ChangedPath, OwnRepository, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
use std::path::{Path, PathBuf};

struct UnsupportedVcs;

impl Vcs for UnsupportedVcs {
    fn revision(&self, _: &Path) -> Result<Revision, VcsError> { unimplemented!() }
    fn changed_between(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Vec<ChangedPath>, VcsError> { unimplemented!() }
    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> { unimplemented!() }
    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> { unimplemented!() }
    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> { unimplemented!() }
    fn ignored_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> { unimplemented!() }
    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { unimplemented!() }
    fn nested_repositories(&self, _: &Path) -> Result<Vec<String>, VcsError> { unimplemented!() }
    fn untracked_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> { unimplemented!() }
    fn shared_store(&self, _: &Path) -> Result<PathBuf, VcsError> { unimplemented!() }
    fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> { unimplemented!() }
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> { unimplemented!() }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> { unimplemented!() }
}

#[test]
fn file_at_revision_defaults_to_unavailable() {
    assert_eq!(UnsupportedVcs.file_at_revision(Path::new("/any"), &Revision("abcd".into()), "file.txt"), Err(VcsError::Unavailable));
}

#[test]
fn unit_a_resolve_revision_defaults_to_unavailable() {
    assert_eq!(UnsupportedVcs.resolve_revision(Path::new("/any"), "HEAD"), Err(VcsError::Unavailable));
}

#[test]
fn unit_a_common_ancestor_defaults_to_unavailable() {
    assert_eq!(UnsupportedVcs.common_ancestor(Path::new("/any"), "main"), Err(VcsError::Unavailable));
}

#[test]
fn unit_a_changes_defaults_to_unavailable() {
    assert_eq!(
        UnsupportedVcs.changes(Path::new("/any"), &crate::ChangesSince::LastRevision),
        Err(VcsError::Unavailable)
    );
}

#[test]
fn unit_a_tracked_changes_defaults_to_unavailable() {
    assert_eq!(UnsupportedVcs.tracked_changes(Path::new("/any")), Err(VcsError::Unavailable));
}

#[test]
fn own_repository_variants_are_copyable_comparable_and_debuggable() {
    let embedded = OwnRepository::Embedded;
    let copied = embedded;
    assert_eq!(copied, embedded.clone());
    assert_ne!(OwnRepository::None, OwnRepository::Embedded);
    assert_ne!(OwnRepository::OtherWorkingCopy, OwnRepository::Embedded);
    assert_ne!(OwnRepository::None, OwnRepository::OtherWorkingCopy);
    assert_eq!(format!("{embedded:?}"), "Embedded");
}

#[test]
fn uncommitted_paths_defaults_to_unavailable() {
    let answer: Result<Vec<crate::UncommittedPath>, VcsError> = UnsupportedVcs.uncommitted_paths(Path::new("/any"));
    assert_eq!(answer, Err(VcsError::Unavailable));
}

#[test]
fn mid_rewrite_defaults_to_unavailable() {
    let answer: Result<bool, VcsError> = UnsupportedVcs.mid_rewrite(Path::new("/any"));
    assert_eq!(answer, Err(VcsError::Unavailable));
}

#[test]
fn own_repository_defaults_to_unavailable() {
    let answer: Result<OwnRepository, VcsError> = UnsupportedVcs.own_repository(Path::new("/any"));
    assert_eq!(answer, Err(VcsError::Unavailable));
}
