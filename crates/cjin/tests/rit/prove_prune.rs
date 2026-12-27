// codechi:test rit
#![cfg(unix)]

use crate::commit_all::commit_all;
use crate::scratch_ting::{ScratchTing, write_program};
use crate::write::write;
use std::process::Command;

#[test]
fn prove_names_no_git_call_when_the_bound_or_a_told_stop_cuts_only_the_prune() {
    let git = Command::new("sh").args(["-c", "command -v git"]).output().unwrap();
    assert!(git.status.success(), "{git:?}");
    let git = std::fs::canonicalize(String::from_utf8(git.stdout).unwrap().trim()).unwrap();
    let bin = tempfile::tempdir().unwrap();
    write_program(&bin.path().join("git"), r#"#!/bin/sh
case " $* " in
  *" worktree list "*)
    : > "$CJIN_TEST_PRUNE"
    if [ "$CJIN_TEST_CUT" = told ]; then kill -TERM "$PPID"; fi
    exec sleep 60 ;;
esac
exec "$CJIN_TEST_REAL_GIT" "$@"
"#, "");
    let path = std::env::var_os("PATH").unwrap();
    let path = std::env::join_paths(std::iter::once(bin.path().to_path_buf()).chain(std::env::split_paths(&path))).unwrap();
    for (cut, args, exit) in [("bound", &["--within", "30s"][..], 0), ("told", &[][..], 5)] {
        let dir = tempfile::tempdir().unwrap();
        let top = dir.path();
        let ting = ScratchTing::new();
        write(top, "jin.toml", "levels = ['zut', 'zit', 'rit']\n[[runner]]\nname = 'py'\nkind = 'pytest'\nroots = ['z']\n\n\
            [[zone]]\nname = 'z'\npaths = ['z']\n");
        write(top, "z/__init__.py", "");
        write(top, ".gitignore", ".ccting/\n__pycache__/\nz/ran\n");
        commit_all(top);
        write(top, "z/test_a.py", "# codechi:test zut\nfrom pathlib import Path\n\ndef test_a():\n    Path(__file__).with_name('ran').touch()\n");
        assert!(Command::new("git").current_dir(top).args(["add", "-A"]).status().unwrap().success());
        let indexed = ting.call("init", top);
        assert!(indexed.status.success(), "{indexed:?}");
        let marker = bin.path().join(cut);
        let out = ting.cjin().current_dir(top).args(["prove", "--level", "zut"]).args(args)
            .env("PATH", &path).env("CJIN_TEST_REAL_GIT", &git).env("CJIN_TEST_CUT", cut)
            .env("CJIN_TEST_PRUNE", &marker).output().unwrap();
        assert!(top.join("z/ran").is_file() && marker.is_file(), "{cut}: {out:?}");
        assert_eq!(out.status.code(), Some(exit), "{cut}: {out:?}");
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        let mut lines = stdout.lines().chain(stderr.lines());
        let told: Vec<_> = lines.clone().filter(|line| line.starts_with("Jin was told to stop; ")).collect();
        if cut == "told" {
            let expected = "Jin was told to stop; it ended 1 run and launched nothing more. What finished is saved. Repeat the same command.";
            assert_eq!(told, [expected], "{out:?}");
            assert_eq!(stdout.lines().rfind(|line| !line.trim().is_empty()), Some(expected), "{out:?}");
        } else {
            assert!(told.is_empty(), "{out:?}");
        }
        assert!(!lines.any(|line| line.contains("git worktree list")), "{cut}: {out:?}");
    }
}
