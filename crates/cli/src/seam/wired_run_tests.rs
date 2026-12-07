use super::left_out_fix::left_out_fix;
use super::wired_run::wired_run;
use super::{RunOutcome, SeamError};
use crate::args::RunArgs;
use crate::integration::scratch_repo::Scratch;
use crate::integration::shell_words::shell_words;

#[test]
fn wired_run_opens_nothing_when_nothing_is_to_run() {
    let rows: Vec<(&str, &str, RunArgs, bool)> = vec![
        ("a check file with a problem", "[[check]]\nid = \"demo\"\n", RunArgs::default(), true),
        (
            "no check selected",
            "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = \"sh -c 'exit 0'\"\n",
            RunArgs { selectors: vec!["other".to_string()], ..RunArgs::default() },
            false,
        ),
    ];
    for (name, file, args, problems) in rows {
        let repo = Scratch::repo();
        repo.write("jin.toml", file);
        repo.add("jin.toml");
        match wired_run(&repo.0, &args) {
            Err(SeamError::Problems(found)) => assert!(problems && !found.is_empty(), "{name}: {found:?}"),
            answer => assert_eq!(answer, Ok(RunOutcome::default()), "{name}"),
        }
        assert!(!repo.0.join(".jin").exists(), "{name}");
    }
}

#[test]
fn wired_run_records_the_package_cover_from_the_before_read() {
    let rows = [
        ("unchanged", shell_words("exit 0", "exit 0")),
        (
            "manifest edited",
            shell_words(
                "printf '[package]\\nname = \"pa\"\\n' > crates/a/Cargo.toml",
                "(echo [package]& echo name = 'pa') > crates/a/Cargo.toml",
            ),
        ),
    ];
    let mut failures = Vec::new();
    for (name, run) in rows {
        let result = std::panic::catch_unwind(|| {
            let repo = Scratch::repo();
            repo.write("jin.toml", &format!("[[check]]\nid = \"demo\"\nkind = \"command\"\nrunner = \"cargo\"\nrun = {run:?}\ncovers = \"package\"\npackage = \"pa\"\n"));
            repo.write("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n");
            repo.write("Cargo.lock", "# fixture lock\n");
            repo.write("crates/a/Cargo.toml", "[package]\nname = \"pa\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[dependencies]\npb = { path = \"../b\" }\n");
            for (dir, package) in [("a", "pa"), ("b", "pb"), ("c", "pc")] {
                if dir != "a" {
                    repo.write(&format!("crates/{dir}/Cargo.toml"), &format!("[package]\nname = \"{package}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"));
                }
                repo.write(&format!("crates/{dir}/src/lib.rs"), "pub fn example() {}\n");
            }
            repo.add(".");
            let output = repo.git(&["-c", "user.name=zit", "-c", "user.email=zit@example.invalid", "commit", "-q", "-m", "fixture"]);
            assert_eq!(output.code, Some(0), "{name}: {output:?}");

            let check = checks::Check {
                runner: Some("cargo".into()),
                ..checks::Check::new("demo".into(), "jin.toml".into(), run, checks::Kind::Command, checks::Cover::Package(Some("pa".into())))
            };
            let folder = runners::read_folder(&repo.0).unwrap();
            let (covered, paths) = runners::covered_code_and_package_in(&folder, &check).unwrap();
            assert_eq!(paths, ["Cargo.lock", "Cargo.toml", "crates/a", "crates/b"], "{name}");

            let outcome = wired_run(&repo.0, &RunArgs::default()).unwrap();
            if name == "manifest edited" {
                assert!(!std::fs::read_to_string(repo.0.join("crates/a/Cargo.toml")).unwrap().contains("../b"), "{name}: command did not edit the manifest");
            }
            assert_eq!(outcome.reports.len(), 1, "{name}: {outcome:?}");
            let receipt_path = match &outcome.reports[0].receipt_file {
                Some(path) => repo.0.join(path),
                None => {
                    let receipts: Vec<_> = std::fs::read_dir(repo.0.join(".jin/receipts/demo")).unwrap()
                        .map(|entry| entry.unwrap().path())
                        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
                        .collect();
                    assert_eq!(receipts.len(), 1, "{name}: {outcome:?}");
                    receipts[0].clone()
                }
            };
            let receipt: serde_json::Value = serde_json::from_slice(&std::fs::read(receipt_path).unwrap()).unwrap();
            let files: Vec<_> = receipt["code"]["files"].as_object().unwrap().keys().map(String::as_str).collect();
            assert_eq!(files, [
                "Cargo.lock", "Cargo.toml", "crates/a/Cargo.toml", "crates/a/src/lib.rs",
                "crates/b/Cargo.toml", "crates/b/src/lib.rs",
            ], "{name}");
            assert_eq!(receipt["code"]["before"].as_str(), Some(covered.hash.as_str()), "{name}");
        });
        if result.is_err() { failures.push(name); }
    }
    assert!(failures.is_empty(), "package cover cases failed: {failures:?}");
}

#[test]
fn wired_run_runs_an_adhoc_command_with_no_check_file() {
    let repo = Scratch::repo();
    let id = if cfg!(windows) { "cmd /C exit 0" } else { "sh -c exit 0" };
    let args = RunArgs { adhoc: Some(shell_words("exit 0", "exit 0")), ..RunArgs::default() };
    let outcome = wired_run(&repo.0, &args).unwrap();
    assert_eq!(outcome.reports.len(), 1);
    let report = &outcome.reports[0];
    assert_eq!((report.id.as_str(), report.kind.as_str(), report.local), (id, "command", true));
    assert_eq!(report.receipt_file, None);
    assert_eq!(outcome.counts.len(), 1);
    assert!(outcome.counts[0].ran);
    assert!(!repo.0.join("validation").exists());
}

#[test]
fn wired_run_refuses_a_left_out_covered_path_but_runs_over_a_deleted_one() {
    let path = "crates/b/src/lib.rs";
    for left_out in [true, false] {
        let repo = Scratch::repo();
        let run = shell_words("exit 0", "exit 0");
        repo.write("jin.toml", &format!("[[check]]\nid = \"b\"\nkind = \"command\"\nrun = {run:?}\ncovers = [\"crates/b\"]\n"));
        repo.write(path, "tracked\n");
        repo.add("jin.toml");
        repo.add(path);
        let output = repo.git(&["-c", "user.name=zit", "-c", "user.email=zit@example.invalid", "commit", "-q", "-m", "c"]);
        assert_eq!(output.code, Some(0), "{output:?}");
        if left_out {
            let output = repo.git(&["update-index", "--skip-worktree", path]);
            assert_eq!(output.code, Some(0), "{output:?}");
        }
        std::fs::remove_file(repo.0.join(path)).unwrap();
        let answer = wired_run(&repo.0, &RunArgs::default());
        if left_out {
            match answer {
                Err(SeamError::LeftOut { check, path: found, fix }) => {
                    assert_eq!((check.as_str(), found.as_str()), ("b", path));
                    assert_eq!(fix, left_out_fix(path, false, procio::which("mr").is_some()));
                }
                other => panic!("left out: {other:?}"),
            }
            assert!(!repo.0.join(".jin").exists());
        } else {
            let outcome = answer.unwrap();
            let ids: Vec<_> = outcome.reports.iter().map(|r| r.id.as_str()).collect();
            assert_eq!(ids, ["b"], "deleted");
        }
    }
}

#[test]
fn wired_run_refuses_a_package_cover_whose_package_is_left_out() {
    let mut failures = Vec::new();
    for path in ["crates/b/Cargo.toml", "crates/b/src/lib.rs"] {
        let result = std::panic::catch_unwind(|| {
            let repo = Scratch::repo();
            repo.write("jin.toml", "[[check]]\nid = \"b\"\nkind = \"test\"\nrunner = \"cargo\"\nrun = \"cargo test -p pb\"\ncovers = \"package\"\npackage = \"pb\"\n");
            repo.write("crates/b/Cargo.toml", "[package]\nname = \"pb\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
            repo.write("crates/b/src/lib.rs", "pub fn b() {}\n");
            repo.add("jin.toml");
            repo.add("crates/b/Cargo.toml");
            repo.add("crates/b/src/lib.rs");
            let output = repo.git(&["-c", "user.name=zit", "-c", "user.email=zit@example.invalid", "commit", "-q", "-m", "c"]);
            assert_eq!(output.code, Some(0), "{path}: {output:?}");
            let output = repo.git(&["update-index", "--skip-worktree", path]);
            assert_eq!(output.code, Some(0), "{path}: {output:?}");
            std::fs::remove_file(repo.0.join(path)).unwrap();
            assert_eq!(
                wired_run(&repo.0, &RunArgs::default()),
                Err(SeamError::LeftOut {
                    check: "b".into(),
                    path: path.into(),
                    fix: left_out_fix(path, false, procio::which("mr").is_some()),
                }),
                "{path}"
            );
            assert!(!repo.0.join(".jin").exists(), "{path}");
        });
        if result.is_err() { failures.push(path); }
    }
    assert!(failures.is_empty(), "package left-out cases failed: {failures:?}");
}

#[test]
fn wired_run_refuses_a_left_out_validation_receipt_outside_the_cover() {
    let path = "validation/jin/x.json";
    let repo = Scratch::repo();
    let run = shell_words("exit 0", "exit 0");
    repo.write("jin.toml", &format!("[[check]]\nid = \"b\"\nkind = \"command\"\nrun = {run:?}\ncovers = [\"crates/b\"]\n"));
    repo.write("crates/b/src/lib.rs", "tracked\n");
    repo.write(path, "{}\n");
    repo.add("jin.toml");
    repo.add("crates/b/src/lib.rs");
    repo.add(path);
    let output = repo.git(&["-c", "user.name=zit", "-c", "user.email=zit@example.invalid", "commit", "-q", "-m", "c"]);
    assert_eq!(output.code, Some(0), "{output:?}");
    let output = repo.git(&["update-index", "--skip-worktree", path]);
    assert_eq!(output.code, Some(0), "{output:?}");
    std::fs::remove_file(repo.0.join(path)).unwrap();
    assert_eq!(
        wired_run(&repo.0, &RunArgs::default()),
        Err(SeamError::LeftOut {
            check: "b".into(),
            path: path.into(),
            fix: left_out_fix(path, false, procio::which("mr").is_some()),
        })
    );
    assert!(!repo.0.join(".jin").exists());
}
