// codechi:test rit
//! The base a change is taken against when `--base` is not given (ruling 66).
#[path = "support/scratch_ting.rs"]
mod scratch_ting;
#[path = "support/ready_ting.rs"]
mod ready_ting;

use ready_ting::ready_ting;
use scratch_ting::ScratchTing;
use std::path::Path;
use std::process::Command;

fn git(top: &Path, args: &[&str]) {
    let ok = Command::new("git").current_dir(top).args(["-c", "user.name=t", "-c", "user.email=t@t"]).args(args).status().unwrap().success();
    assert!(ok, "git {args:?}");
}

#[test]
fn a_detached_head_is_no_upstream() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    ready_ting(&ting);
    std::fs::write(top.join("jin.toml"), "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"z\"]\n").unwrap();
    git(top, &["init", "-q", "-b", "main"]);
    git(top, &["add", "-A"]);
    git(top, &["commit", "-qm", "one"]);
    git(top, &["checkout", "-q", "--detach"]);
    let out = ting.cjin().current_dir(top).args(["prove", "--level", "zut", "--plan"]).output().unwrap();
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(0), "{said}");
    assert!(!said.contains("tool fault: git"), "{said}");
    assert!(said.contains("nothing changed against HEAD"), "{said}");
}

#[test]
fn a_failed_merge_base_with_an_upstream_is_a_git_fault() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    ting.write_wrapper("#!/bin/sh\nexit 2\n", "@echo off\r\nexit /b 2\r\n");
    std::fs::write(top.join("jin.toml"), "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"z\"]\n").unwrap();
    git(top, &["init", "-q", "-b", "main"]);
    git(top, &["add", "-A"]);
    git(top, &["commit", "-qm", "one"]);
    git(top, &["checkout", "-q", "--orphan", "elsewhere"]);
    git(top, &["commit", "-qm", "unrelated"]);
    git(top, &["checkout", "-q", "main"]);
    git(top, &["branch", "-q", "--set-upstream-to=elsewhere"]);
    let out = ting.cjin().current_dir(top).env("CCTING_STATE_DIR", ting.wrapper().parent().unwrap().parent().unwrap().join("ting"))
        .args(["prove", "--level", "zut", "--plan"]).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(4), "{stderr}");
    let last = stderr.lines().last().unwrap();
    assert!(last.contains("tool fault: git;") && last.contains("slower path:"), "{stderr}");
    assert!(stderr.contains("git finds no merge-base with it") && stderr.contains("--base <revision>"), "{stderr}");
}
