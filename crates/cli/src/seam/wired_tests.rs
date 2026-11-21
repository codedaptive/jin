use super::{Proving, SeamError, Wired};
use crate::args::RunArgs;
use crate::integration::scratch_repo::Scratch;

#[test]
fn wired_run_outside_git_is_not_a_repository_for_checks_and_adhoc_alike() {
    let outside = Scratch::new();
    let adhoc = RunArgs { adhoc: Some(vec!["sh".to_string(), "-c".to_string(), "exit 0".to_string()]), ..Default::default() };
    for (name, args) in [("declared checks", RunArgs::default()), ("ad-hoc command", adhoc)] {
        assert_eq!(Wired.run(&outside.0, &args), Err(SeamError::NotGitRepo), "{name}");
        assert!(!outside.0.join(".tensile").exists(), "{name}");
    }
}
