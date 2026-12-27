// codechi:test zit
#![cfg(target_os = "macos")]

use std::os::unix::fs::symlink;
use std::path::Path;
use std::process::Command;

#[test]
fn write_context_leaves_no_homebrew_links_in_tools() {
    assert!(Path::new("/opt/homebrew/bin/bash").is_file(), "Homebrew bash is required for this test");
    let repo = tempfile::tempdir().unwrap();
    let state = tempfile::tempdir().unwrap();
    let env = scratch_procs::StateTemp::new(tempfile::tempdir().unwrap());
    std::fs::create_dir(env.path().join("home")).unwrap();
    std::fs::create_dir(repo.path().join("z")).unwrap();
    std::fs::write(repo.path().join("jin.toml"),
        "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nprogram = \"python3\"\nroots = [\"z\"]\n\n[[zone]]\nname = \"z\"\npaths = [\"z\"]\n").unwrap();
    for args in [
        &["init", "-q", "-b", "main"][..],
        &["add", "-A"],
        &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"],
    ] {
        let output = Command::new("git").current_dir(repo.path()).args(args).output().unwrap();
        assert!(output.status.success(), "git {args:?}: {output:?}");
    }

    let run_forget = || {
        Command::new(env!("CARGO_BIN_EXE_cjin"))
            .current_dir(repo.path())
            .env_remove("CJIN_CONFIG")
            .env("CJIN_STATE_DIR", state.path())
            .env("HOME", env.path().join("home"))
            .env("CCTING_STATE_DIR", env.path().join("ting"))
            .env("CCTING_DAEMON_RETRY_MS", "0")
            .args(["forget", "some_test", "--because", "reason"])
            .output().unwrap()
    };
    let first = run_forget();
    let folders: Vec<_> = std::fs::read_dir(state.path()).unwrap()
        .map(|entry| entry.unwrap().path()).filter(|path| path.is_dir()).collect();
    assert_eq!(folders.len(), 1, "expected one repository state folder; command: {first:?}");
    let tools = folders[0].join("tools");
    assert!(tools.is_dir(), "tools folder missing; command: {first:?}");
    let offenders = || -> Vec<_> {
        std::fs::read_dir(&tools).unwrap().map(|entry| entry.unwrap())
            .filter_map(|entry| {
                if !entry.file_type().unwrap().is_symlink() { return None; }
                let target = std::fs::read_link(entry.path()).unwrap();
                target.starts_with("/opt/homebrew").then(|| (entry.path(), target))
            }).collect()
    };
    let initial = offenders();
    let sh = tools.join("sh");
    if std::fs::symlink_metadata(&sh).is_ok() {
        std::fs::remove_file(&sh).unwrap();
    }
    symlink("/opt/homebrew/bin/bash", &sh).unwrap();
    let clang = tools.join("clang");
    if std::fs::symlink_metadata(&clang).is_ok() {
        std::fs::remove_file(&clang).unwrap();
    }
    symlink("/opt/homebrew/opt/llvm/bin/clang", &clang).unwrap();
    let second = run_forget();
    let after_seed = offenders();
    assert!(initial.is_empty() && after_seed.is_empty(),
        "Homebrew symlinks: initial={initial:?}, after seed={after_seed:?}; second command: {second:?}");
}
