use super::support::{check, shell, TempDir};
use checks::Kind;
use receipts::Verdict;
use runners::RunOptions;
use std::fs;
use std::path::Path;
use std::process::Command;

fn git(dir: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
}

fn submodule_repo() -> TempDir {
    let dir = TempDir::new();
    fs::create_dir(dir.outside("subsrc")).unwrap();
    git(&dir.outside("subsrc"), &["init", "-q"]);
    fs::write(dir.outside("subsrc/file.txt"), "hello\n").unwrap();
    git(&dir.outside("subsrc"), &["add", "."]);
    git(&dir.outside("subsrc"), &["commit", "-qm", "source"]);
    git(&dir.path(""), &["-c", "protocol.file.allow=always", "submodule", "add", dir.outside("subsrc").to_str().unwrap(), "sub"]);
    git(&dir.path(""), &["add", "."]);
    git(&dir.path(""), &["commit", "-qm", "add submodule"]);
    dir
}

macro_rules! sealed_cases {
    ($( $name:ident: $dirty:literal ),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                let dir = submodule_repo();
                if $dirty {
                    fs::write(dir.path("sub/file.txt"), "edited\n").unwrap();
                }
                let check = check(Kind::Command, None, &shell("grep -q hello sub/file.txt", "findstr /C:hello sub\\file.txt >nul"));
                let options = RunOptions { sealed: true, ..RunOptions::default() };
                let result = dir.run_with(&check, &options);
                if $dirty {
                    assert_eq!(result.outcome.verdict, Verdict::Broken, "{}", result.outcome.reason);
                    assert_eq!(result.outcome.reason, "the submodule sub has changes not yet committed: save them first");
                    assert!(result.report.is_none());
                } else {
                    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
                    assert!(result.code_before.is_some());
                    assert_eq!(result.code_before, result.code_after);
                    assert!(fs::read_dir(dir.outside("scratch")).unwrap().all(|entry|
                        !entry.unwrap().file_name().to_string_lossy().starts_with("sealed-")));
                }
            }
        )+
    };
}

sealed_cases! {
    req3_sealed_clean_submodule: false,
    req3_sealed_dirty_submodule: true,
}

fn sealed_repository_case(case: &str) {
    let dir = TempDir::new();
    fs::write(dir.path("outer.txt"), "outer\n").unwrap();
    git(&dir.path(""), &["add", "outer.txt"]);
    git(&dir.path(""), &["commit", "-qm", "initial"]);

    match case {
        "absent" | "empty_submodule" => {
            git(&dir.path(""), &["update-index", "--add", "--cacheinfo", "160000,1111111111111111111111111111111111111111,sub"]);
            if case == "empty_submodule" {
                fs::create_dir(dir.path("sub")).unwrap();
            }
        }
        "committed_nested" | "empty_nested" | "dirty_nested" => {
            git(&dir.path(""), &["init", "-q", "nested"]);
            if case == "committed_nested" {
                fs::write(dir.path("nested/file.txt"), "hello\n").unwrap();
                git(&dir.path("nested"), &["add", "file.txt"]);
                git(&dir.path("nested"), &["commit", "-qm", "initial"]);
            } else if case == "dirty_nested" {
                fs::write(dir.path("nested/a.txt"), "hello\n").unwrap();
            }
        }
        _ => unreachable!(),
    }
    let (unix, windows) = if case == "committed_nested" {
        ("grep -q hello nested/file.txt", "findstr /C:hello nested\\file.txt >nul")
    } else {
        ("true", "exit 0")
    };
    let check = check(Kind::Command, None, &shell(unix, windows));
    let options = RunOptions { sealed: true, ..RunOptions::default() };
    let result = dir.run_with(&check, &options);
    if case == "dirty_nested" {
        assert_eq!(result.outcome.verdict, Verdict::Broken, "{}", result.outcome.reason);
        assert_eq!(result.outcome.reason, "the nested repository nested has changes not yet committed: save them first");
        assert!(result.report.is_none());
    } else {
        assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
        assert!(result.code_before.is_some());
        assert_eq!(result.code_before, result.code_after);
        assert!(fs::read_dir(dir.outside("scratch")).unwrap().all(|entry|
            !entry.unwrap().file_name().to_string_lossy().starts_with("sealed-")));
    }
}

macro_rules! sealed_repository_cases {
    ($($name:ident: $case:literal),+ $(,)?) => {
        $(#[test] fn $name() { sealed_repository_case($case); })+
    };
}

sealed_repository_cases! {
    req3_sealed_absent_declared_submodule: "absent",
    req3_sealed_empty_declared_submodule: "empty_submodule",
    req3_sealed_nested_repository_with_commit: "committed_nested",
    req3_sealed_empty_nested_repository: "empty_nested",
    req3_sealed_nested_repository_with_changes_refused: "dirty_nested",
}
