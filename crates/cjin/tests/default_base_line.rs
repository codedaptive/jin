// codechi:test zit
#[path = "support/scratch_ting.rs"]
mod scratch_ting;
#[path = "support/ready_ting.rs"]
mod ready_ting;

use ready_ting::ready_ting;
use scratch_ting::ScratchTing;
use std::path::Path;
use std::process::Command;

fn git(top: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(top)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

#[test]
fn prove_reports_default_base() {
    let mut failures = Vec::new();
    for (name, explicit_base, upstream, json) in [
        ("fork point text", false, false, false),
        ("fork point json", false, false, true),
        ("explicit base", true, false, false),
        ("upstream", false, true, false),
    ] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let top = dir.path();
            let ting = ScratchTing::new();
            ready_ting(&ting);
            std::fs::write(top.join("jin.toml"), "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"z\"]\n").unwrap();
            std::fs::create_dir(top.join("z")).unwrap();
            git(top, &["init", "-q", "-b", "develop"]);
            git(top, &["add", "-A"]);
            git(top, &["commit", "-qm", "one"]);
            git(top, &["checkout", "-qb", "feature"]);
            std::fs::write(top.join("z/test_a.py"), "def test_a():\n    pass\n").unwrap();
            git(top, &["add", "-A"]);
            git(top, &["commit", "-qm", "feature"]);
            if upstream {
                git(top, &["branch", "-q", "--set-upstream-to=develop"]);
            }
            let commit = git(top, &["merge-base", "HEAD", "develop"]);
            let sentence = format!("no upstream: taken against the fork point from develop ({commit}); give --base <rev> to take another");
            let run = |as_json: bool| {
                let mut command = ting.cjin();
                command.current_dir(top).args(["prove", "--level", "zut", "--plan"]);
                if explicit_base {
                    command.args(["--base", "develop"]);
                }
                if as_json {
                    command.arg("--json");
                }
                let out = command.output().unwrap();
                assert!(out.status.success(), "{name}: stdout={} stderr={}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
                String::from_utf8(out.stdout).unwrap()
            };
            if explicit_base || upstream {
                let text = run(false);
                assert!(!text.lines().any(|line| line.starts_with("no upstream")), "{name}: {text}");
                let output = run(true);
                let value: serde_json::Value = serde_json::from_str(&output).unwrap();
                assert_eq!(value.get("default_base"), Some(&serde_json::Value::Null), "{name}: {output}");
            } else if json {
                let output = run(true);
                let value: serde_json::Value = serde_json::from_str(&output).unwrap();
                assert_eq!(value.get("default_base").and_then(|v| v.as_str()), Some(sentence.as_str()), "{name}: {output}");
            } else {
                let text = run(false);
                let lines: Vec<_> = text.lines().collect();
                assert_eq!(lines.get(1), Some(&sentence.as_str()), "{name}: {text}");
                assert_eq!(lines.last(), Some(&sentence.as_str()), "{name}: {text}");
            }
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
