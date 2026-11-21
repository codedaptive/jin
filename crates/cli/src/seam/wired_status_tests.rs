use super::wired_status::wired_status;
use super::SeamError;
use crate::args::StatusArgs;
use crate::integration::scratch_repo::Scratch;

#[test]
fn wired_status_outside_git_is_not_a_repository() {
    let outside = Scratch::new();
    assert_eq!(wired_status(&outside.0, &StatusArgs::default()), Err(SeamError::NotGitRepo));
}
