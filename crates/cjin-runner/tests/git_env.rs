// codechi:test zit
use std::{env, process::Command};

#[test]
fn git_call_uses_the_requested_repository_and_its_config() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path();
    let git = |args: &[&str]| {
        let mut command = Command::new("git");
        for (name, _) in env::vars_os() {
            if name.to_ascii_uppercase().as_encoded_bytes().starts_with(b"GIT_") {
                command.env_remove(name);
            }
        }
        let out = command.current_dir(repo).args(args).output().unwrap();
        assert!(out.status.success(), "{out:?}");
        out.stdout
    };
    git(&["init"]);
    git(&["config", "user.name", "Test User"]);
    git(&["config", "user.email", "test@example.invalid"]);
    git(&["config", "jin.probe", "local"]);
    git(&["commit", "--no-gpg-sign", "--allow-empty", "-m", "initial"]);
    let head = git(&["rev-parse", "HEAD"]);

    unsafe {
        env::set_var("GIT_DIR", repo.join("not-a-repository"));
        env::set_var("GIT_CONFIG_COUNT", "1");
        env::set_var("GIT_CONFIG_KEY_0", "jin.probe");
        env::set_var("GIT_CONFIG_VALUE_0", "injected");
    }
    let (revision, _) = cjin_runner::git_call_met(repo, &["rev-parse", "HEAD"], None).unwrap();
    let (config, _) = cjin_runner::git_call_met(repo, &["config", "--get", "jin.probe"], None).unwrap();
    assert_eq!((revision.status.code(), revision.stdout), (Some(0), head));
    assert_eq!((config.status.code(), config.stdout), (Some(0), b"local\n".to_vec()));
}
