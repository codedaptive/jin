use crate::runner_from_run;

fn runner(words: &[&str]) -> Option<&'static str> {
    let run: Vec<String> = words.iter().map(|w| w.to_string()).collect();
    runner_from_run(&run)
}

#[test]
fn cargo_with_test_or_nextest_is_cargo() {
    assert_eq!(runner(&["cargo", "test", "-p", "store"]), Some("cargo"));
    assert_eq!(runner(&["cargo", "nextest", "run"]), Some("cargo"));
    assert_eq!(runner(&["cargo", "+nightly", "test"]), Some("cargo"));
    assert_eq!(runner(&["/usr/local/bin/cargo", "test"]), Some("cargo"));
    assert_eq!(runner(&["C:\\Users\\me\\.cargo\\bin\\cargo.exe", "test"]), Some("cargo"));
}

#[test]
fn cargo_without_a_test_word_is_none() {
    assert_eq!(runner(&["cargo", "build"]), None);
    assert_eq!(runner(&["cargo"]), None);
}

#[test]
fn swift_xcodebuild_and_go_need_test() {
    assert_eq!(runner(&["swift", "test"]), Some("swift"));
    assert_eq!(runner(&["xcodebuild", "-scheme", "App", "test"]), Some("xcodebuild"));
    assert_eq!(runner(&["go", "test", "./..."]), Some("go"));
    assert_eq!(runner(&["swift", "build"]), None);
    assert_eq!(runner(&["xcodebuild", "build"]), None);
    assert_eq!(runner(&["go", "vet"]), None);
}

#[test]
fn pytest_directly_or_as_a_python_module() {
    assert_eq!(runner(&["pytest", "search/tests"]), Some("pytest"));
    assert_eq!(runner(&[".venv/bin/pytest"]), Some("pytest"));
    assert_eq!(runner(&["python", "-m", "pytest", "-q"]), Some("pytest"));
    assert_eq!(runner(&["python3", "-X", "dev", "-m", "pytest"]), Some("pytest"));
}

#[test]
fn python_without_dash_m_pytest_is_none() {
    assert_eq!(runner(&["python3", "pytest"]), None);
    assert_eq!(runner(&["python", "-m", "unittest"]), None);
    assert_eq!(runner(&["python", "-m"]), None);
}

#[test]
fn jest_and_vitest_directly_or_through_a_package_runner() {
    assert_eq!(runner(&["jest"]), Some("jest"));
    assert_eq!(runner(&["node_modules/.bin/vitest", "run"]), Some("vitest"));
    assert_eq!(runner(&["npx", "jest", "--ci"]), Some("jest"));
    assert_eq!(runner(&["pnpm", "exec", "vitest"]), Some("vitest"));
    assert_eq!(runner(&["yarn", "jest"]), Some("jest"));
    assert_eq!(runner(&["bunx", "vitest"]), Some("vitest"));
    assert_eq!(runner(&["npx.cmd", "jest"]), Some("jest"));
}

#[test]
fn a_package_runner_without_jest_or_vitest_is_none() {
    assert_eq!(runner(&["npx", "mocha"]), None);
    assert_eq!(runner(&["pnpm", "test"]), None);
}

#[test]
fn python_launchers_run_pytest_through_run() {
    assert_eq!(runner(&["poetry", "run", "pytest"]), Some("pytest"));
    assert_eq!(runner(&["pipenv", "run", "pytest", "-x"]), Some("pytest"));
    assert_eq!(runner(&["pdm", "run", "python", "-m", "pytest", "-q"]), Some("pytest"));
    assert_eq!(runner(&["hatch", "run", "pytest"]), Some("pytest"));
    assert_eq!(runner(&["rye", "run", "pytest"]), Some("pytest"));
    assert_eq!(runner(&["poetry", "run", "--", "pytest"]), Some("pytest"));
    assert_eq!(runner(&["poetry", "-q", "run", "pytest"]), Some("pytest"));
    assert_eq!(runner(&["poetry", "-C", "sub", "run", "pytest"]), Some("pytest"));
    assert_eq!(runner(&["poetry", "--project=p", "run", "pytest"]), Some("pytest"));
    assert_eq!(runner(&["poetry", "run", "-C", "sub", "pytest"]), Some("pytest"));
    assert_eq!(runner(&["pipenv", "--python", "3.11", "run", "pytest"]), Some("pytest"));
    assert_eq!(runner(&["pipenv", "run", "--system", "pytest"]), Some("pytest"));
    assert_eq!(runner(&["pipenv", "run", "python3", "-m", "pytest"]), Some("pytest"));
    assert_eq!(runner(&["pdm", "-c", "f", "run", "pytest"]), Some("pytest"));
    assert_eq!(runner(&["pdm", "run", "-p", "sub", "pytest"]), Some("pytest"));
    assert_eq!(runner(&["hatch", "-e", "test", "run", "pytest"]), Some("pytest"));
    assert_eq!(runner(&["hatch", "run", "+py=3.10", "pytest"]), Some("pytest"));
    assert_eq!(runner(&["rye", "--env-file", "f", "run", "pytest"]), Some("pytest"));
    assert_eq!(runner(&["rye", "run", "--pyproject", "p", "pytest"]), Some("pytest"));
    assert_eq!(runner(&["C:\\tools\\poetry.exe", "run", "pytest"]), Some("pytest"));
}

#[test]
fn python_launchers_without_run_pytest_are_none() {
    assert_eq!(runner(&["poetry", "add", "pytest"]), None);
    assert_eq!(runner(&["pdm", "install", "pytest"]), None);
    assert_eq!(runner(&["poetry", "install"]), None);
    assert_eq!(runner(&["pipenv", "run", "python", "app.py"]), None);
    assert_eq!(runner(&["poetry", "run", "cargo", "test"]), None);
    assert_eq!(runner(&["hatch", "run"]), None);
    assert_eq!(runner(&["hatch", "-e", "test", "install", "pytest"]), None);
    assert_eq!(runner(&["rye", "--env-file", "f", "add", "pytest"]), None);
}

#[test]
fn launchers_pass_unlisted_options_over_and_only_python_launchers_give_pytest() {
    assert_eq!(runner(&["poetry", "--foo", "run", "pytest"]), Some("pytest"));
    assert_eq!(runner(&["pdm", "run", "--unlisted", "pytest"]), Some("pytest"));
    assert_eq!(runner(&["hatch", "run", "-x", "pytest"]), Some("pytest"));
    assert_eq!(runner(&["pipenv", "run", "--system", "--foo", "pytest"]), Some("pytest"));
    assert_eq!(runner(&["bun", "--foo", "x", "pytest"]), None);
    assert_eq!(runner(&["yarn", "run", "pytest"]), None);
}

#[test]
fn bun_gives_jest_or_vitest_only_through_x() {
    assert_eq!(runner(&["bun", "x", "vitest", "run"]), Some("vitest"));
    assert_eq!(runner(&["bun", "x", "jest"]), Some("jest"));
    assert_eq!(runner(&["bun", "run", "vitest"]), None);
    assert_eq!(runner(&["bun", "vitest"]), None);
    assert_eq!(runner(&["bun", "test"]), None);
    assert_eq!(runner(&["bun", "install"]), None);
}

#[test]
fn unknown_programs_and_an_empty_command_are_none() {
    assert_eq!(runner(&["scripts/itest.sh"]), None);
    assert_eq!(runner(&["make", "test"]), None);
    assert_eq!(runner(&[]), None);
}

#[test]
fn the_word_test_only_counts_after_the_program() {
    assert_eq!(runner(&["test", "cargo"]), None);
}
