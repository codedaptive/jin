// codechi:test zit
//! The base a change is taken against when `--base` is not given (ruling 66).
#[path = "support/scratch_ting.rs"]
mod scratch_ting;

use scratch_ting::ScratchTing;
use std::path::Path;
use std::process::Command;

fn git(top: &Path, args: &[&str]) {
    let ok = Command::new("git").current_dir(top).args(["-c", "user.name=t", "-c", "user.email=t@t"]).args(args).status().unwrap().success();
    assert!(ok, "git {args:?}");
}

#[test]
fn a_failed_merge_base_with_an_upstream_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    std::fs::write(top.join("jin.toml"), "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"z\"]\n").unwrap();
    git(top, &["init", "-q", "-b", "main"]);
    git(top, &["add", "-A"]);
    git(top, &["commit", "-qm", "one"]);
    git(top, &["checkout", "-q", "--orphan", "elsewhere"]);
    git(top, &["commit", "-qm", "unrelated"]);
    git(top, &["checkout", "-q", "main"]);
    git(top, &["branch", "-q", "--set-upstream-to=elsewhere"]);
    let out = ting.cjin().current_dir(top)
        .args(["prove", "--level", "zut", "--plan"]).output().unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(3), "{text}");
    assert!(text.contains("git finds no merge-base with it") && text.contains("--base <revision>"), "{text}");
}

#[test]
fn prove_chooses_the_default_or_explicit_base() {
    let mut failed = Vec::new();
    for (row, changed, default) in [
        ("upstream", true, None),
        ("local develop", true, Some("fork")),
        ("origin/develop", true, Some("fork")),
        ("neither", false, Some("head")),
        ("detached", true, Some("fork")),
        ("explicit", false, None),
    ] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let state = tempfile::tempdir().unwrap();
            let top = dir.path();
            std::fs::create_dir(top.join("z")).unwrap();
            std::fs::write(top.join("jin.toml"), "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"z\"]\n\n[[zone]]\nname = \"z\"\npaths = [\"z\"]\n").unwrap();
            std::fs::write(top.join("z/__init__.py"), "").unwrap();
            std::fs::write(top.join(".gitignore"), ".ccting/\n").unwrap();
            git(top, &["init", "-q", "-b", "develop"]);
            git(top, &["add", "-A"]);
            git(top, &["commit", "-qm", "fork"]);
            let fork = Command::new("git").current_dir(top).args(["rev-parse", "HEAD"]).output().unwrap();
            assert!(fork.status.success(), "{row}: {fork:?}");
            let fork = String::from_utf8(fork.stdout).unwrap();
            let fork = fork.trim();
            git(top, &["checkout", "-qb", "feature"]);
            std::fs::write(top.join("z/test_change.py"), "# codechi:test zut\n\ndef test_change():\n    assert True\n").unwrap();
            git(top, &["add", "-A"]);
            git(top, &["commit", "-qm", "feature change"]);
            git(top, &["checkout", "-q", "develop"]);
            std::fs::write(top.join("develop-only"), "advance\n").unwrap();
            git(top, &["add", "-A"]);
            git(top, &["commit", "-qm", "advance develop"]);
            if row == "origin/develop" {
                git(top, &["update-ref", "refs/remotes/origin/develop", "HEAD"]);
            }
            git(top, &["checkout", "-q", "feature"]);
            if row == "local develop" {
                git(top, &["update-ref", "refs/remotes/origin/develop", "HEAD"]);
            }
            if row == "upstream" {
                git(top, &["branch", "-q", "--set-upstream-to=develop"]);
            }
            if row == "origin/develop" || row == "neither" {
                git(top, &["branch", "-qD", "develop"]);
            }
            if row == "detached" {
                git(top, &["checkout", "-q", "--detach"]);
            }
            let indexed = Command::new(std::env::var_os("CJIN_CCTING").unwrap_or_else(|| "ccting".into()))
                .arg("init").arg(top).output().unwrap();
            assert!(indexed.status.success(), "{row}: Ting initialization: {indexed:?}");
            let mut command = Command::new(env!("CARGO_BIN_EXE_cjin"));
            command.current_dir(top).env_remove("CJIN_CONFIG").env("CJIN_STATE_DIR", state.path())
                .args(["prove", "--level", "zut", "--plan"]);
            if row == "explicit" {
                command.args(["--base", "HEAD"]);
            }
            let out = command.output().unwrap();
            let stdout = String::from_utf8_lossy(&out.stdout);
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert_eq!(out.status.code(), Some(0), "{row}: {stdout}\n{stderr}");
            assert_eq!(stdout.contains("zone:z zut:"), changed, "{row}: {stdout}\n{stderr}");
            match default {
                Some(kind) => {
                    let line = if kind == "fork" {
                        format!("no upstream: taken against the fork point from develop ({fork}); give --base <rev> to take another")
                    } else {
                        "no upstream and no develop: taken against HEAD; give --base <rev> to prove committed work".to_string()
                    };
                    assert!(stdout.matches(line.as_str()).count() >= 2, "{row}: {stdout}\n{stderr}");
                    assert_eq!(stdout.lines().last(), Some(line.as_str()), "{row}: {stdout}\n{stderr}");
                }
                None => assert!(!stdout.contains("no upstream") && !stderr.contains("no upstream"), "{row}: {stdout}\n{stderr}"),
            }
        });
        if result.is_err() {
            failed.push(row);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
