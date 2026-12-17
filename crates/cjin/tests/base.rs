// codechi:test rit
//! The base a change is taken against when `--base` is not given (ruling 66).
use std::path::Path;
use std::process::Command;

fn git(top: &Path, args: &[&str]) {
    let ok = Command::new("git").current_dir(top).args(["-c", "user.name=t", "-c", "user.email=t@t"]).args(args).status().unwrap().success();
    assert!(ok, "git {args:?}");
}

/// With an upstream branch git finds no merge-base with, `prove` refuses and says the fix, never taking the change
/// against `HEAD` as if nothing were unpushed.
#[test]
fn a_failed_merge_base_with_an_upstream_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let state = tempfile::tempdir().unwrap();
    let top = dir.path();
    std::fs::write(top.join("jin.toml"), "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"z\"]\n").unwrap();
    git(top, &["init", "-q", "-b", "main"]);
    git(top, &["add", "-A"]);
    git(top, &["commit", "-qm", "one"]);
    git(top, &["checkout", "-q", "--orphan", "elsewhere"]);
    git(top, &["commit", "-qm", "unrelated"]);
    git(top, &["checkout", "-q", "main"]);
    git(top, &["branch", "-q", "--set-upstream-to=elsewhere"]);
    let out = Command::new(env!("CARGO_BIN_EXE_cjin")).current_dir(top).env_remove("CJIN_CONFIG").env("CJIN_STATE_DIR", state.path())
        .args(["prove", "--level", "zut", "--plan"]).output().unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(3), "{text}");
    assert!(text.contains("git finds no merge-base with it") && text.contains("--base <revision>"), "{text}");
}
