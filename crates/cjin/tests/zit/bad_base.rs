// codechi:test zit

use crate::git_out::git_out;
use crate::ready_ting::ready_ting;
use crate::scratch_ting::ScratchTing;

#[test]
fn prove_with_a_base_naming_no_commit_is_a_usage_fault() {
    let mut failures = Vec::new();
    for (name, base, plan, expected_code) in [
        ("unknown revision with plan", "nosuchrev", true, 4),
        ("unknown revision without plan", "nosuchrev", false, 4),
        ("dash revision with plan", "-x", true, 4),
        ("existing revision with plan", "develop", true, 0),
    ] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let top = dir.path();
            let ting = ScratchTing::stand_in();
            ready_ting(&ting);
            std::fs::write(top.join("jin.toml"), "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"z\"]\n").unwrap();
            std::fs::create_dir(top.join("z")).unwrap();
            std::fs::write(top.join("z/test_a.py"), "from pathlib import Path\n\ndef test_a():\n    Path(__file__).with_name('ran').write_text('ran')\n").unwrap();
            git_out(top, &["init", "-q", "-b", "develop"]);
            git_out(top, &["add", "-A"]);
            git_out(top, &["commit", "-qm", "one"]);
            let mut command = ting.cjin();
            command.current_dir(top).args(["prove", "--level", "zut", "--base", base]);
            if plan {
                command.arg("--plan");
            }
            let out = command.output().unwrap();
            let stderr = String::from_utf8(out.stderr).unwrap();
            assert_eq!(out.status.code(), Some(expected_code), "{name}: {stderr}");
            if expected_code == 4 {
                let last = stderr.lines().last().unwrap_or_default();
                assert!(last.contains("tool fault: usage;"), "{name}: {stderr}");
                assert!(last.contains("slower path:"), "{name}: {stderr}");
                let cause = format!("--base {base} names no commit");
                assert_eq!(stderr.matches(&cause).count(), 1, "{name}: {stderr}");
            }
            assert!(!top.join("z/ran").exists(), "{name}: a test ran");
        });
        if result.is_err() {
            failures.push(name);
            eprintln!("FAIL: {name}");
        } else {
            eprintln!("PASS: {name}");
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn prove_in_a_repository_without_a_commit_is_no_commit_and_a_head_naming_a_tree_is_git() {
    let mut failures = Vec::new();
    for (name, plan, tree) in [
        ("unborn, --plan", true, false),
        ("unborn, no --plan", false, false),
        ("HEAD names a tree, --plan", true, true),
    ] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let top = dir.path();
            let ting = ScratchTing::stand_in();
            ready_ting(&ting);
            std::fs::write(top.join("jin.toml"), "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"z\"]\n").unwrap();
            std::fs::create_dir(top.join("z")).unwrap();
            std::fs::write(top.join("z/test_a.py"), "from pathlib import Path\n\ndef test_a():\n    Path(__file__).with_name('ran').write_text('ran')\n").unwrap();
            git_out(top, &["init", "-q", "-b", "main"]);
            git_out(top, &["add", "-A"]);
            if tree {
                git_out(top, &["commit", "-qm", "one"]);
                let id = git_out(top, &["rev-parse", "HEAD^{tree}"]);
                std::fs::write(top.join(".git/HEAD"), format!("{id}\n")).unwrap();
            }
            let mut command = ting.cjin();
            command.current_dir(top).args(["prove", "--level", "zut"]);
            if plan { command.arg("--plan"); }
            let out = command.output().unwrap();
            let stderr = String::from_utf8(out.stderr).unwrap();
            assert_eq!(out.status.code(), Some(4), "{name}: {stderr}");
            let last = stderr.lines().last().unwrap_or_default();
            if tree {
                assert_eq!(last, "cjin: tool fault: git; slower path: the same command once git answers", "{name}: {stderr}");
                assert_eq!(stderr.lines().filter(|line| line.ends_with("; HEAD's history cannot be read")).count(), 1, "{name}: {stderr}");
            } else {
                assert_eq!(last, "cjin: tool fault: no-commit; slower path: the repository's first commit, then the same command", "{name}: {stderr}");
                assert_eq!(std::fs::read_dir(ting.jin_state()).unwrap().count(), 0, "{name}");
            }
            assert!(!top.join("z/ran").exists(), "{name}: a test ran");
        });
        if result.is_err() {
            failures.push(name);
            eprintln!("FAIL: {name}");
        } else {
            eprintln!("PASS: {name}");
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
