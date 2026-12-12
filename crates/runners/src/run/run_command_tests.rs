use std::ffi::OsString;
use std::path::{Path, PathBuf};

use checks::Kind;

use super::run_command::run_command;
use super::test_check::check;

fn words(list: &[&str]) -> Vec<OsString> {
    list.iter().map(OsString::from).collect()
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| (*name).to_string()).collect()
}

#[test]
fn a_top_level_check_runs_from_the_repository_root_with_its_words() {
    let cmd = run_command(&check(Kind::Command, None, &["make", "lint", "-j4"]), Path::new("/repo"), &[]);
    assert_eq!(cmd.program, OsString::from("make"));
    assert_eq!(cmd.args, words(&["lint", "-j4"]));
    assert_eq!(cmd.cwd, Some(PathBuf::from("/repo")));
    assert_eq!(cmd.env, vec![]);
    assert_eq!(cmd.env_remove, Vec::<OsString>::new());
    assert_eq!(cmd.stdin, Vec::<u8>::new());
    assert_eq!(cmd.timeout, None);
}

#[test]
fn a_nested_check_runs_from_its_files_folder() {
    let mut nested = check(Kind::Command, None, &["make"]);
    nested.file = "crates/app/jin.toml".into();
    assert_eq!(run_command(&nested, Path::new("/repo"), &[]).cwd, Some(PathBuf::from("/repo/crates/app")));
}

#[test]
fn a_relative_program_path_is_passed_as_written_with_the_check_folder_as_cwd() {
    let mut nested = check(Kind::Command, None, &["./scripts/lint.sh", "--all"]);
    nested.file = "sub/jin.toml".into();
    let cmd = run_command(&nested, Path::new("/repo"), &[]);
    assert_eq!(cmd.program, OsString::from("./scripts/lint.sh"));
    assert_eq!(cmd.cwd, Some(PathBuf::from("/repo/sub")));
    assert_eq!(cmd.args, words(&["--all"]));
}

#[test]
fn a_bare_name_and_an_absolute_path_stay_as_written() {
    let cmd = run_command(&check(Kind::Command, None, &["make"]), Path::new("/repo"), &[]);
    assert_eq!(cmd.program, OsString::from("make"));
    let cmd = run_command(&check(Kind::Command, None, &["/usr/bin/make"]), Path::new("/repo"), &[]);
    assert_eq!(cmd.program, OsString::from("/usr/bin/make"));
}

#[test]
fn the_checks_env_is_set_in_name_order() {
    let mut with_env = check(Kind::Command, None, &["make"]);
    with_env.env.insert("RUST_LOG".into(), "debug".into());
    with_env.env.insert("CI".into(), "1".into());
    let cmd = run_command(&with_env, Path::new("/repo"), &[]);
    assert_eq!(
        cmd.env,
        vec![(OsString::from("CI"), OsString::from("1")), (OsString::from("RUST_LOG"), OsString::from("debug"))]
    );
}

#[test]
fn a_cargo_test_check_is_narrowed_to_the_named_tests() {
    let cargo = check(Kind::Test, Some("cargo"), &["cargo", "test"]);
    let cmd = run_command(&cargo, Path::new("/repo"), &names(&["adds", "subtracts"]));
    assert_eq!(cmd.program, OsString::from("cargo"));
    assert_eq!(cmd.args, words(&["test", "--", "adds", "subtracts", "--exact"]));
}

#[test]
fn a_cargo_test_check_with_no_names_runs_as_declared() {
    let cargo = check(Kind::Test, Some("cargo"), &["cargo", "test"]);
    assert_eq!(run_command(&cargo, Path::new("/repo"), &[]).args, words(&["test"]));
}

#[test]
fn other_checks_ignore_the_names() {
    let junit = check(Kind::Test, Some("junit"), &["./gradlew", "test"]);
    let cmd = run_command(&junit, Path::new("/repo"), &names(&["adds"]));
    assert_eq!(cmd.args, words(&["test"]));
    let command = check(Kind::Command, Some("cargo"), &["cargo", "clippy"]);
    assert_eq!(run_command(&command, Path::new("/repo"), &names(&["adds"])).args, words(&["clippy"]));
}

#[test]
fn a_named_set_its_runner_cannot_build_runs_the_whole_words() {
    let under_make = check(Kind::Test, Some("cargo"), &["make", "test"]);
    let cmd = run_command(&under_make, Path::new("/repo"), &names(&["adds"]));
    assert_eq!(cmd.program, OsString::from("make"));
    assert_eq!(cmd.args, words(&["test"]));
}

#[test]
fn an_empty_run_gives_an_empty_program() {
    let cmd = run_command(&check(Kind::Command, None, &[]), Path::new("/repo"), &[]);
    assert_eq!(cmd.program, OsString::new());
    assert_eq!(cmd.args, Vec::<OsString>::new());
}

/// One case of the reporting flag: the check's runner, words and named tests, and the program and args expected.
struct Reported {
    case: &'static str,
    runner: &'static str,
    run: &'static [&'static str],
    named: &'static [&'static str],
    program: &'static str,
    args: &'static [&'static str],
}

#[test]
fn a_pytest_go_or_vitest_check_is_given_its_reporting_flag_after_the_narrowing() {
    let rows = [
        Reported {
            case: "plain pytest gets -v",
            runner: "pytest",
            run: &["pytest", "search/tests"],
            named: &[],
            program: "pytest",
            args: &["--durations=0", "-v", "search/tests"],
        },
        Reported {
            case: "pytest -v is not doubled",
            runner: "pytest",
            run: &["pytest", "-v", "tests"],
            named: &[],
            program: "pytest",
            args: &["--durations=0", "-v", "tests"],
        },
        Reported {
            case: "a narrowed pytest run gets -v before its node ids",
            runner: "pytest",
            run: &["python3", "-m", "pytest", "-k", "slow", "tests"],
            named: &["tests/test_a.py::test_x"],
            program: "python3",
            args: &["-m", "pytest", "--durations=0", "-v", "tests/test_a.py::test_x"],
        },
        Reported {
            case: "a narrowed pytest -q run gets -vv before its node ids",
            runner: "pytest",
            run: &["pytest", "-q", "tests"],
            named: &["tests/test_a.py::test_x"],
            program: "pytest",
            args: &["--durations=0", "-vv", "-q", "tests/test_a.py::test_x"],
        },
        Reported {
            case: "plain go test gets -v",
            runner: "go",
            run: &["go", "test", "./..."],
            named: &[],
            program: "go",
            args: &["test", "-v", "./..."],
        },
        Reported {
            case: "a narrowed go run gets -v after test, ahead of its -run pattern",
            runner: "go",
            run: &["go", "test", "./..."],
            named: &["TestPass"],
            program: "go",
            args: &["test", "-v", "-run=^(TestPass)$", "./..."],
        },
        Reported {
            case: "go test -json is kept",
            runner: "go",
            run: &["go", "test", "-json", "./..."],
            named: &[],
            program: "go",
            args: &["test", "-json", "./..."],
        },
        Reported {
            case: "plain vitest gets the verbose reporter",
            runner: "vitest",
            run: &["npx", "vitest", "run"],
            named: &[],
            program: "npx",
            args: &["vitest", "run", "--reporter=verbose"],
        },
        Reported {
            case: "a narrowed vitest run gets the verbose reporter after its file and pattern",
            runner: "vitest",
            run: &["npx", "vitest", "run"],
            named: &["src/a.test.ts > sum > adds"],
            program: "npx",
            args: &["vitest", "run", "src/a.test.ts", "-t", "(?:^| )(?:sum(?: | > )adds)$", "--reporter=verbose"],
        },
        Reported {
            case: "cargo is unchanged",
            runner: "cargo",
            run: &["cargo", "test"],
            named: &[],
            program: "cargo",
            args: &["test"],
        },
    ];
    for row in rows {
        let cmd = run_command(&check(Kind::Test, Some(row.runner), row.run), Path::new("/repo"), &names(row.named));
        assert_eq!(cmd.program, OsString::from(row.program), "{}", row.case);
        assert_eq!(cmd.args, words(row.args), "{}", row.case);
    }
}
