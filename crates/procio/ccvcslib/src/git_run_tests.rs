use crate::git_reply::GitReply;
use crate::git_run::git_run;
use crate::test_temp_dir::TempDir;
use crate::GitEnvPolicy;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// A new, empty git repository at `dir`, made with the repository-redirecting variables removed so an inherited
/// GIT_DIR cannot point the init elsewhere.
fn init_repo(dir: &Path) -> PathBuf {
    std::fs::create_dir_all(dir).expect("mkdir");
    let status = Command::new("git")
        .args(["init", "-q"])
        .current_dir(dir)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_COMMON_DIR")
        .stdin(Stdio::null())
        .status()
        .expect("git runs");
    assert!(status.success(), "git init failed in {}", dir.display());
    dir.to_path_buf()
}

/// The top level `git rev-parse --show-toplevel` prints for `repo`, line end included: git_run keeps stdout as written.
fn top_level_line(repo: &Path) -> Vec<u8> {
    format!("{}\n", repo.to_str().expect("utf-8 temp path")).into_bytes()
}

#[test]
fn a_successful_call_is_its_untrimmed_stdout() {
    let tmp = TempDir::new("grun-ok");
    let repo = init_repo(&tmp.join("repo"));
    let reply = git_run(&repo, &["rev-parse", "--show-toplevel"], GitEnvPolicy::Lifecycle);
    assert_eq!(reply, GitReply::Ok(top_level_line(&repo)));
}

#[test]
fn a_failing_call_is_its_exit() {
    // Outside a repository rev-parse dies with git's fatal exit, 128.
    let tmp = TempDir::new("grun-fail");
    let reply = git_run(&tmp.path, &["rev-parse", "--show-toplevel"], GitEnvPolicy::Hook);
    assert!(matches!(reply, GitReply::Exit { status: Some(128), .. }), "{reply:?}");
}

#[test]
fn a_missing_working_directory_is_unavailable() {
    let tmp = TempDir::new("grun-nodir");
    assert_eq!(git_run(&tmp.join("absent"), &["--version"], GitEnvPolicy::Lifecycle), GitReply::Unavailable);
}

/// Set by `inherited_git_variables_are_removed_in_a_child_process` for the child it spawns: the repository the
/// child asks git about.
const CHILD_REPO: &str = "CCVCSLIB_GIT_RUN_CHILD_REPO";
/// The repository the child's inherited `GIT_DIR` and `GIT_WORK_TREE` point at.
const CHILD_FOREIGN: &str = "CCVCSLIB_GIT_RUN_CHILD_FOREIGN";

/// The child's half: runs only inside the child process the test below spawns (a normal run returns at once),
/// so the inherited `GIT_*` variables never touch this process's environment, which every test shares.
#[test]
fn child_answers_from_its_cwd_despite_inherited_git_variables() {
    let (Ok(repo), Ok(foreign)) = (std::env::var(CHILD_REPO), std::env::var(CHILD_FOREIGN)) else {
        return;
    };
    // The inherited variables do redirect a plain git call: without the removal the answer would be `foreign`.
    let plain = std::process::Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .current_dir(&repo)
        .output()
        .expect("git runs");
    assert_eq!(String::from_utf8_lossy(&plain.stdout).trim(), foreign);
    for policy in [GitEnvPolicy::Lifecycle, GitEnvPolicy::Hook] {
        let reply = git_run(Path::new(&repo), &["rev-parse", "--show-toplevel"], policy);
        assert_eq!(reply, GitReply::Ok(top_level_line(Path::new(&repo))), "{policy:?}");
    }
}

#[cfg(unix)]
#[test]
fn child_sees_safe_git_environment_for_both_policies() {
    if std::env::var_os("CCVCSLIB_GIT_RUN_ENV_CHILD").is_none() {
        return;
    }
    let tmp = TempDir::new("grun-safe-env");
    let repo = init_repo(&tmp.join("repo"));
    let mut failures = Vec::new();
    for policy in [GitEnvPolicy::Lifecycle, GitEnvPolicy::Hook] {
        let reply = git_run(&repo, &["-c", "alias.showenv=!env", "showenv"], policy);
        let GitReply::Ok(stdout) = reply else {
            panic!("{policy:?}: {reply:?}");
        };
        let stdout = String::from_utf8(stdout).expect("utf-8 environment");
        for expected in ["GIT_TERMINAL_PROMPT=0", "GIT_OPTIONAL_LOCKS=0"] {
            if !stdout.lines().any(|line| line == expected) {
                failures.push(format!("{policy:?}: missing {expected}"));
            }
        }
        if stdout.lines().any(|line| line.starts_with("GIT_GLOB_PATHSPECS=")) {
            failures.push(format!("{policy:?}: GIT_GLOB_PATHSPECS was inherited"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[cfg(unix)]
#[test]
fn inherited_git_controls_are_sanitized_in_a_child_process() {
    let out = Command::new(std::env::current_exe().expect("test binary"))
        .args([
            "--exact",
            "git_run_integration::child_sees_safe_git_environment_for_both_policies",
            "--test-threads=1",
        ])
        .env("CCVCSLIB_GIT_RUN_ENV_CHILD", "1")
        .env("GIT_TERMINAL_PROMPT", "1")
        .env("GIT_OPTIONAL_LOCKS", "1")
        .env("GIT_GLOB_PATHSPECS", "1")
        .output()
        .expect("child runs");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{stdout}{}", String::from_utf8_lossy(&out.stderr));
    assert!(stdout.contains("1 passed"), "{stdout}");
}

#[test]
fn inherited_git_variables_are_removed_in_a_child_process() {
    let tmp = TempDir::new("grun-env");
    let repo = init_repo(&tmp.join("repo"));
    let foreign = init_repo(&tmp.join("foreign"));
    let out = std::process::Command::new(std::env::current_exe().expect("test binary"))
        .args([
            "--exact",
            "git_run_integration::child_answers_from_its_cwd_despite_inherited_git_variables",
            "--test-threads=1",
        ])
        .env(CHILD_REPO, &repo)
        .env(CHILD_FOREIGN, &foreign)
        .env("GIT_DIR", foreign.join(".git"))
        .env("GIT_WORK_TREE", &foreign)
        .output()
        .expect("child runs");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{stdout}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(stdout.contains("1 passed"), "{stdout}");
}
