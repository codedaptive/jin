use super::wired_proven::wired_proven;
use super::SeamError;
use crate::args::ProvenArgs;
use crate::integration::scratch_repo::Scratch;

#[test]
fn wired_proven_outside_git_is_not_a_repository() {
    let outside = Scratch::new();
    let args = ProvenArgs { commit: "HEAD".to_string(), ..Default::default() };
    assert_eq!(wired_proven(&outside.0, &args), Err(SeamError::NotGitRepo));
}
