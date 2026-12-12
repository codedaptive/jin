//! `ccjin run` through `Wired` in a git repository each test makes. A row whose fix names Wuji (spec s8) runs in the
//! two children `wuji_child` makes, so its expected fix follows the child's PATH, not this machine's: those tests are
//! Unix only, as symlinks are.
use crate::args::RunArgs;
use crate::seam::{Proving, RunOutcome, SeamError, Wired};

use super::scratch_repo::Scratch;
use super::shell_words::shell_words;
#[cfg(unix)]
use super::wuji_child::wuji_child;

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
        match Wired.run(&repo.0, &args) {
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
            repo.write("jin.toml", &format!(
                "[[check]]\nid = \"demo\"\nkind = \"command\"\nrunner = \"cargo\"\nrun = {run:?}\n\
                 covers = \"package\"\npackage = \"pa\"\n"
            ));
            repo.write("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n");
            repo.write("Cargo.lock", "# fixture lock\n");
            repo.write(
                "crates/a/Cargo.toml",
                "[package]\nname = \"pa\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\
                 [dependencies]\npb = { path = \"../b\" }\n",
            );
            for (dir, package) in [("a", "pa"), ("b", "pb"), ("c", "pc")] {
                if dir != "a" {
                    repo.write(
                        &format!("crates/{dir}/Cargo.toml"),
                        &format!("[package]\nname = \"{package}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
                    );
                }
                repo.write(&format!("crates/{dir}/src/lib.rs"), "pub fn example() {}\n");
            }
            repo.add(".");
            let output = repo.git(&[
                "-c", "user.name=zit", "-c", "user.email=zit@example.invalid", "commit", "-q", "-m", "fixture",
            ]);
            assert_eq!(output.code, Some(0), "{name}: {output:?}");

            let check = checks::Check {
                runner: Some("cargo".into()),
                ..checks::Check::new(
                    "demo".into(),
                    "jin.toml".into(),
                    run,
                    checks::Kind::Command,
                    checks::Cover::Package(Some("pa".into())),
                )
            };
            let folder = runners::read_folder(&repo.0).unwrap();
            let (covered, paths) = runners::covered_code_and_package_in(&folder, &check).unwrap();
            assert_eq!(paths, ["Cargo.lock", "Cargo.toml", "crates/a", "crates/b"], "{name}");

            let outcome = Wired.run(&repo.0, &RunArgs::default()).unwrap();
            if name == "manifest edited" {
                assert!(
                    !std::fs::read_to_string(repo.0.join("crates/a/Cargo.toml")).unwrap().contains("../b"),
                    "{name}: command did not edit the manifest"
                );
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
            let digests: std::collections::BTreeMap<String, String> = serde_json::from_slice(
                &std::fs::read(repo.0.join(format!(".jin/digests/{}.json", receipt["id"].as_str().unwrap()))).unwrap(),
            ).unwrap();
            let files: Vec<_> = digests.into_keys().collect();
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
    let outcome = Wired.run(&repo.0, &args).unwrap();
    assert_eq!(outcome.reports.len(), 1);
    let report = &outcome.reports[0];
    assert_eq!((report.id.as_str(), report.kind.as_str(), report.local), (id, "command", true));
    assert_eq!(report.receipt_file, None);
    assert_eq!(outcome.counts.len(), 1);
    assert!(outcome.counts[0].ran);
    assert!(!repo.0.join("validation").exists());
}

// Not on Windows: its fix follows the PATH wuji_child sets, made of symlinks.
#[cfg(unix)]
#[test]
fn wired_run_refuses_a_left_out_covered_path_but_runs_over_a_deleted_one() {
    let Some(wuji) = wuji_child(
        "integration::wired_run_tests::wired_run_refuses_a_left_out_covered_path_but_runs_over_a_deleted_one",
    ) else {
        return;
    };
    let path = "crates/b/src/lib.rs";
    for left_out in [true, false] {
        let repo = Scratch::repo();
        let run = shell_words("exit 0", "exit 0");
        repo.write(
            "jin.toml",
            &format!("[[check]]\nid = \"b\"\nkind = \"command\"\nrun = {run:?}\ncovers = [\"crates/b\"]\n"),
        );
        repo.write(path, "tracked\n");
        repo.add("jin.toml");
        repo.add(path);
        let output =
            repo.git(&["-c", "user.name=zit", "-c", "user.email=zit@example.invalid", "commit", "-q", "-m", "c"]);
        assert_eq!(output.code, Some(0), "{output:?}");
        if left_out {
            let output = repo.git(&["sparse-checkout", "set", "--no-cone", "/*", "!/crates/b/src/lib.rs"]);
            assert_eq!(output.code, Some(0), "{output:?}");
        } else {
            std::fs::remove_file(repo.0.join(path)).unwrap();
        }
        assert!(!repo.0.join(path).exists());
        let answer = Wired.run(&repo.0, &RunArgs::default());
        if left_out {
            match answer {
                Err(SeamError::LeftOut { paths, fix }) => {
                    assert_eq!(paths, vec![("crates".to_string(), vec!["b".to_string()])]);
                    assert_eq!(fix, if wuji { "ccwuji need crates" } else { "git sparse-checkout add /crates" });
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

// Not on Windows: its fix follows the PATH wuji_child sets, made of symlinks.
#[cfg(unix)]
#[test]
fn wired_run_refuses_a_package_cover_whose_package_is_left_out() {
    let Some(wuji) =
        wuji_child("integration::wired_run_tests::wired_run_refuses_a_package_cover_whose_package_is_left_out")
    else {
        return;
    };
    let mut failures = Vec::new();
    // `crates/b/src` tracks only lib.rs, so leaving lib.rs out names the folder once.
    for (path, named, wuji_fix, git_fix) in [
        (
            "crates/b/Cargo.toml",
            "crates/b/Cargo.toml",
            "ccwuji need crates/b/Cargo.toml",
            "git sparse-checkout add crates/b/Cargo.toml",
        ),
        ("crates/b/src/lib.rs", "crates/b/src", "ccwuji need crates/b/src", "git sparse-checkout add crates/b/src"),
    ] {
        let result = std::panic::catch_unwind(|| {
            let repo = Scratch::repo();
            repo.write(
                "jin.toml",
                "[[check]]\nid = \"b\"\nkind = \"test\"\nrunner = \"cargo\"\nrun = \"cargo test -p pb\"\n\
                 covers = \"package\"\npackage = \"pb\"\n",
            );
            repo.write(
                "crates/b/Cargo.toml",
                "[package]\nname = \"pb\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
            );
            repo.write("crates/b/src/lib.rs", "pub fn b() {}\n");
            repo.add("jin.toml");
            repo.add("crates/b/Cargo.toml");
            repo.add("crates/b/src/lib.rs");
            let output =
                repo.git(&["-c", "user.name=zit", "-c", "user.email=zit@example.invalid", "commit", "-q", "-m", "c"]);
            assert_eq!(output.code, Some(0), "{path}: {output:?}");
            let output = repo.git(&["sparse-checkout", "set", "--no-cone", "/*", &format!("!/{path}")]);
            assert_eq!(output.code, Some(0), "{path}: {output:?}");
            assert!(!repo.0.join(path).exists(), "{path}");
            assert_eq!(
                Wired.run(&repo.0, &RunArgs::default()),
                Err(SeamError::LeftOut {
                    paths: vec![(named.into(), vec!["b".into()])],
                    fix: if wuji { wuji_fix.into() } else { git_fix.into() },
                }),
                "{path}"
            );
            assert!(!repo.0.join(".jin").exists(), "{path}");
        });
        if result.is_err() { failures.push(path); }
    }
    assert!(failures.is_empty(), "package left-out cases failed: {failures:?}");
}

// Not on Windows: its fix follows the PATH wuji_child sets, made of symlinks.
#[cfg(unix)]
#[test]
fn wired_run_refuses_a_left_out_validation_receipt_outside_the_cover() {
    let Some(wuji) =
        wuji_child("integration::wired_run_tests::wired_run_refuses_a_left_out_validation_receipt_outside_the_cover")
    else {
        return;
    };
    let path = "validation/jin/x.json";
    let repo = Scratch::repo();
    let run = shell_words("exit 0", "exit 0");
    repo.write(
        "jin.toml",
        &format!("[[check]]\nid = \"b\"\nkind = \"command\"\nrun = {run:?}\ncovers = [\"crates/b\"]\n"),
    );
    repo.write("crates/b/src/lib.rs", "tracked\n");
    repo.write(path, "{}\n");
    repo.add("jin.toml");
    repo.add("crates/b/src/lib.rs");
    repo.add(path);
    let output =
        repo.git(&["-c", "user.name=zit", "-c", "user.email=zit@example.invalid", "commit", "-q", "-m", "c"]);
    assert_eq!(output.code, Some(0), "{output:?}");
    let output = repo.git(&["sparse-checkout", "set", "--no-cone", "/*", "!/validation/jin/x.json"]);
    assert_eq!(output.code, Some(0), "{output:?}");
    assert!(!repo.0.join(path).exists());
    assert_eq!(
        Wired.run(&repo.0, &RunArgs::default()),
        Err(SeamError::LeftOut {
            paths: vec![("validation/jin".into(), vec!["b".into()])],
            fix: if wuji {
                "ccwuji need validation/jin".into()
            } else {
                "git sparse-checkout add validation/jin".into()
            },
        })
    );
    assert!(!repo.0.join(".jin").exists());
}

#[test]
fn wired_run_refuses_once_naming_left_out_root_files_and_folders_in_jj() {
    let mut failures: Vec<String> = Vec::new();
    for (name, folder, paths, fix) in [
        ("jj root", false, ["a.txt", "b.txt", "c.txt"], "jj sparse set --add=a.txt --add=b.txt --add=c.txt"),
        ("jj folder", true, ["lib/a.txt", "lib/b.txt", "lib/sub/c.txt"], "jj sparse set --add=lib"),
    ] {
        if procio::which("jj").is_none() {
            failures.push(format!("{name}: jj not installed"));
            continue;
        }
        if std::panic::catch_unwind(|| refuses_once(name, true, folder, paths, fix)).is_err() {
            failures.push(name.into());
        }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}

// Not on Windows: its fix follows the PATH wuji_child sets, made of symlinks.
#[cfg(unix)]
#[test]
fn wired_run_refuses_once_naming_left_out_root_files_and_folders_in_git() {
    let Some(wuji) =
        wuji_child("integration::wired_run_tests::wired_run_refuses_once_naming_left_out_root_files_and_folders_in_git")
    else {
        return;
    };
    let mut failures: Vec<String> = Vec::new();
    for (name, folder, paths, wuji_fix, git_fix) in [
        (
            "git root",
            false,
            ["a.txt", "b.txt", "c.txt"],
            "ccwuji need a.txt; ccwuji need b.txt; ccwuji need c.txt",
            "git sparse-checkout add /a.txt /b.txt /c.txt",
        ),
        (
            "git folder",
            true,
            ["lib/a.txt", "lib/b.txt", "lib/sub/c.txt"],
            "ccwuji need lib",
            "git sparse-checkout add /lib",
        ),
    ] {
        let fix = if wuji { wuji_fix } else { git_fix };
        if std::panic::catch_unwind(|| refuses_once(name, false, folder, paths, fix)).is_err() {
            failures.push(name.into());
        }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}

/// One row of the left-out root files and folders tests: a check covering `paths` (as the folder `lib` when `folder`),
/// those paths left out by git's or, with `is_jj`, jj's sparse patterns, and the one refusal `Wired.run` answers,
/// naming them with `fix`.
fn refuses_once(name: &str, is_jj: bool, folder: bool, paths: [&str; 3], fix: &str) {
    let repo = Scratch::repo();
    let run = shell_words("exit 0", "exit 0");
    let covers = if folder { "\"lib\"" } else { "\"a.txt\", \"b.txt\", \"c.txt\"" };
    repo.write(
        "jin.toml",
        &format!("[[check]]\nid = \"abc\"\nkind = \"command\"\nrun = {run:?}\ncovers = [{covers}]\n"),
    );
    for path in paths { repo.write(path, "tracked\n"); }
    if folder { repo.write("keep.txt", "tracked\n"); }
    repo.add(".");
    let output =
        repo.git(&["-c", "user.name=zit", "-c", "user.email=zit@example.invalid", "commit", "-q", "-m", "fixture"]);
    assert_eq!(output.code, Some(0), "{name}: {output:?}");
    if is_jj {
        repo.write(".git/jj-test-config.toml", "[user]\nname = \"zit\"\nemail = \"zit@example.invalid\"\n");
        let sparse: &[&str] = if folder {
            &["sparse", "set", "--clear", "--add", "jin.toml", "--add", "keep.txt"]
        } else {
            &["sparse", "set", "--clear", "--add", "jin.toml"]
        };
        for args in [&["git", "init", "--colocate"][..], sparse] {
            let output = procio::run(&procio::Cmd {
                args: args.iter().map(|arg| (*arg).into()).collect(),
                cwd: Some(repo.0.clone()),
                env: vec![
                    ("HOME".into(), repo.0.clone().into_os_string()),
                    ("XDG_CONFIG_HOME".into(), repo.0.join(".git/test-xdg").into_os_string()),
                    ("JJ_CONFIG".into(), repo.0.join(".git/jj-test-config.toml").into_os_string()),
                    ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
                    ("GIT_CONFIG_GLOBAL".into(), repo.0.join(".git/no-global-config").into_os_string()),
                ],
                env_remove: vec!["GIT_DIR".into(), "GIT_WORK_TREE".into(), "GIT_INDEX_FILE".into()],
                ..procio::Cmd::new("jj")
            }).unwrap();
            assert_eq!(output.code, Some(0), "{name} {args:?}: {output:?}");
        }
    } else {
        let patterns: &[&str] = if folder { &["/*", "!/lib/"] } else { &["/*", "!/a.txt", "!/b.txt", "!/c.txt"] };
        let output = repo.git(&[&["sparse-checkout", "set", "--no-cone"][..], patterns].concat());
        assert_eq!(output.code, Some(0), "{name}: {output:?}");
    }
    for path in paths { assert!(!repo.0.join(path).exists(), "{name}: {path}"); }
    if folder { assert!(repo.0.join("keep.txt").exists(), "{name}"); }
    let expected_paths = if folder {
        vec![("lib".into(), vec!["abc".into()])]
    } else {
        vec![
            ("a.txt".into(), vec!["abc".into()]),
            ("b.txt".into(), vec!["abc".into()]),
            ("c.txt".into(), vec!["abc".into()]),
        ]
    };
    assert_eq!(Wired.run(&repo.0, &RunArgs::default()), Err(SeamError::LeftOut {
        paths: expected_paths,
        fix: fix.into(),
    }), "{name}");
    assert!(!repo.0.join(".jin").exists(), "{name}");
}
