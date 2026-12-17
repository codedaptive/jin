// codechi:test rit
//! Trial 2 (TRIAL-2.md): each refusal or wrong behaviour the tester met, done again on a small repository of the same
//! kind, with what rulings 75 to 78 say must happen instead.

use super::fixture::{checked, Repo};
use std::fs;

/// Writes `text` to `file` as it is, with no declaration line added.
fn raw(repo: &Repo, file: &str, text: &str) {
    let path = repo.root.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// Prepends each `<path>\t<line>` of `lines` to its file, as the tester's apply.py did.
fn apply(repo: &Repo, lines: &str) {
    for row in lines.lines() {
        let (file, line) = row.split_once('\t').unwrap_or_else(|| panic!("not <path>\\t<line>: {row}"));
        let path = repo.root.join(file);
        let text = fs::read_to_string(&path).unwrap();
        fs::write(path, format!("{line}\n{text}")).unwrap();
    }
}

/// A script that logs each call it is given, one line each, then runs Ting with it.
fn counting_ting(repo: &Repo) -> (std::path::PathBuf, std::path::PathBuf) {
    let dir = repo.root.parent().unwrap().join("counting");
    fs::create_dir_all(&dir).unwrap();
    let log = dir.join("calls.log");
    let script = dir.join("ccting");
    let ting = std::env::var("CJIN_CCTING").unwrap_or_else(|_| "ccting".into());
    let real = String::from_utf8(std::process::Command::new("/bin/sh").args(["-c", &format!("command -v {ting}")]).output().unwrap().stdout).unwrap();
    fs::write(&script, format!("#!/bin/sh\necho \"$1 $2 $3 $4\" >> '{}'\nexec '{}' \"$@\"\n", log.display(), real.trim())).unwrap();
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    (script, log)
}

/// Item 1 (ruling 70): `init --undeclared` on a package whose test files sit beside its sources (`*_tests.rs`), as in
/// ting, says before it asks how many calls Ting gets at most, keeps to them, and asks one call per question however
/// many test files it counts. Item 7: the report says that "tests" counts the test files, declared or not.
#[test]
fn item_1_init_undeclared_states_a_ceiling_of_ting_calls_and_keeps_to_it() {
    let repo = Repo::cargo(&["crates/a", "crates/b"], "");
    let mut lib = String::new();
    for n in 0..12 {
        lib.push_str(&format!("pub mod m{n};\n"));
        raw(&repo, &format!("crates/a/src/m{n}.rs"), &format!(
            "pub fn f{n}() -> i32 {{\n    {n}\n}}\n\n#[cfg(test)]\n#[path = \"m{n}_tests.rs\"]\nmod m{n}_tests;\n"
        ));
        raw(&repo, &format!("crates/a/src/m{n}_tests.rs"), &format!("use super::*;\n\n#[test]\nfn f{n}_is_{n}() {{\n    assert_eq!(f{n}(), {n});\n}}\n"));
    }
    raw(&repo, "crates/a/src/lib.rs", &lib);
    raw(&repo, "crates/b/src/lib.rs", "pub fn two() -> i32 {\n    2\n}\n");
    repo.commit();
    repo.index();
    let report = repo.text(&["init"], 0);
    assert!(report.contains("\"tests\" counts the test files among them, whether they declare a level or not"), "{report}");
    repo.commit();
    repo.index();
    let (script, log) = counting_ting(&repo);
    let out = repo.cjin(&["init", "--undeclared"]).env("CJIN_CCTING", &script).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    let lines = checked(out, 0);
    assert_eq!(lines.lines().filter(|l| l.contains("_tests.rs\t// codechi:test")).count(), 12, "{lines}");
    let ceiling: usize = stderr.split("Ting is asked at most ").nth(1).and_then(|rest| rest.split(' ').next())
        .and_then(|n| n.parse().ok()).unwrap_or_else(|| panic!("no ceiling said: {stderr}"));
    let calls = fs::read_to_string(&log).unwrap_or_default();
    let measured = calls.lines().filter(|l| l.starts_with("affected ")).count();
    assert!(measured <= ceiling, "{measured} calls past the ceiling of {ceiling}: {stderr}");
    assert!(stderr.contains("1 filter to a question"), "{stderr}");
}

/// Item 2 (ruling 77): in a Rust package, a test module in a file of its own (`*_tests.rs` by `#[path]`, `tests.rs` by
/// `mod tests;`) that declares no level is a test file. A change that reaches it is refused with the exact line to
/// add, and it never runs as tests inside product code.
#[test]
fn item_2_an_undeclared_test_module_file_is_refused_with_its_line_not_run_as_product_code() {
    let repo = Repo::cargo(&["crates/a"], "");
    raw(&repo, "crates/a/src/lib.rs", "pub mod ws;\npub fn one() -> i32 {\n    1\n}\n\n#[cfg(test)]\nmod tests;\n");
    raw(&repo, "crates/a/src/tests.rs", "use super::*;\n\n#[test]\nfn one_is_one() {\n    assert_eq!(one(), 1);\n}\n");
    raw(&repo, "crates/a/src/ws.rs", "pub fn space(c: char) -> bool {\n    c == ' '\n}\n\n#[cfg(test)]\n#[path = \"ws_tests.rs\"]\nmod ws_tests;\n");
    raw(&repo, "crates/a/src/ws_tests.rs", "use super::*;\n\n#[test]\nfn a_space_is_space() {\n    assert!(space(' '));\n}\n");
    raw(&repo, "jin.toml", &format!("{}\n[[zone]]\nname = \"a\"\npaths = [\"crates/a\"]\n", fs::read_to_string(repo.root.join("jin.toml")).unwrap()));
    repo.commit();
    raw(&repo, "crates/a/src/ws.rs", "pub fn space(c: char) -> bool {\n    c == ' ' || c == '\\t'\n}\n\n#[cfg(test)]\n#[path = \"ws_tests.rs\"]\nmod ws_tests;\n");
    raw(&repo, "crates/a/src/tests.rs", "use super::*;\n\n#[test]\nfn one_is_one() {\n    assert_eq!(one(), 1, \"one\");\n}\n");
    let out = repo.cjin(&["prove", "--level", "zut", "--base", "HEAD"]).output().unwrap();
    let text = checked(out, 3);
    assert!(text.contains("crates/a/src/ws_tests.rs declares no level. Add this line on its first lines, before any code (an attribute such as #![cfg(unix)] is code): // codechi:test <level>"), "{text}");
    assert!(text.contains("crates/a/src/tests.rs declares no level. Add this line on its first lines, before any code (an attribute such as #![cfg(unix)] is code): // codechi:test <level>"), "{text}");
    assert!(!text.contains("inside product code"), "{text}");
}

/// Item 3 (ruling 75): committing the declaration lines `init --undeclared` gives selects nothing: the next plan with
/// the default base (the merge-base with the upstream branch, before the declarations) names no test file as new or
/// changed.
#[test]
fn item_3_committing_the_declarations_selects_nothing() {
    let repo = Repo::new("[[runner]]\nname='py'\nkind='pytest'\nprogram='/opt/homebrew/bin/python3'\nroots=['tests']\n\n[[zone]]\nname='shop'\npaths=['shop']\n");
    repo.write("pytest.ini", "[pytest]\naddopts = --disable-plugin-autoload --assert=plain\n");
    raw(&repo, "shop/__init__.py", "");
    raw(&repo, "shop/cart.py", "def total(prices):\n    return sum(prices)\n");
    raw(&repo, "tests/test_cart.py", "from shop.cart import total\n\n\ndef test_total():\n    assert total([1, 2]) == 3\n");
    raw(&repo, "tests/test_more.py", "from shop.cart import total\n\n\ndef test_empty():\n    assert total([]) == 0\n");
    repo.commit();
    repo.git(&["branch", "upstream"]);
    repo.git(&["branch", "--set-upstream-to=upstream"]);
    repo.index();
    let lines = checked(repo.cjin(&["init", "--undeclared"]).output().unwrap(), 0);
    let lines: String = lines.lines().filter(|l| l.contains('\t')).map(|l| format!("{l}\n")).collect();
    assert_eq!(lines.lines().count(), 2, "{lines}");
    apply(&repo, &lines);
    repo.commit();
    let plan = checked(repo.cjin(&["prove", "--level", "rit", "--plan"]).output().unwrap(), 0);
    assert!(!plan.contains("new or changed test file"), "{plan}");
    assert!(!plan.contains("tests/test_cart.py") && !plan.contains("tests/test_more.py"), "{plan}");
}

/// Items 4, 5 and 7 (rulings 71 and 76): a Swift package with no `jin.toml`. A verb that needs it shows a table that
/// fits (a swift runner), never a Cargo root the repository does not have. While its build fails, `cjin init` refuses,
/// says it built Swift, and writes nothing: no `jin.toml`, no runner table, no zone. Once the build is fixed, `init`
/// writes the swift runner and drafts the zones.
#[test]
fn items_4_5_a_swift_package_with_no_jin_toml_and_a_failed_build() {
    let repo = super::swift::package("");
    fs::remove_file(repo.root.join("jin.toml")).unwrap();
    raw(&repo, "Sources/Core/Broken.swift", "public func broken() -> Int {\n    return \"not an int\"\n}\n");
    repo.commit();
    let plan = repo.cjin(&["prove", "--level", "zut", "--plan"]).output().unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&plan.stdout), String::from_utf8_lossy(&plan.stderr));
    assert!(text.contains("kind = \"swift\"") && !text.contains("roots = [\"crates\"]"), "{text}");
    repo.index();
    let refused = checked(repo.cjin(&["init"]).output().unwrap(), 3);
    assert!(refused.contains("the Swift build of the tests"), "{refused}");
    assert!(refused.contains("a Swift package's tests are built") && !refused.contains("a Cargo package's test targets"), "{refused}");
    assert!(!repo.root.join("jin.toml").exists(), "a refused init wrote jin.toml: {refused}");
    fs::remove_file(repo.root.join("Sources/Core/Broken.swift")).unwrap();
    repo.git(&["add", "-A"]);
    repo.index();
    let done = checked(repo.cjin(&["init"]).output().unwrap(), 0);
    let written = fs::read_to_string(repo.root.join("jin.toml")).unwrap();
    assert!(written.contains("kind = \"swift\"") && written.contains("[[zone]]"), "{written}\n{done}");
}

/// Item 6 (ruling 78): a change that reaches only a test file in no zone that declares no level is never planned as
/// "no test" at the repository level. And once the package's build fails, a plan refuses for the swift root and says
/// why, as `prove` does, never planning its tests as known.
#[test]
fn item_6_the_repository_level_is_never_no_test_for_tests_that_cannot_be_known() {
    let repo = super::swift::package(super::swift::ZONES);
    fs::remove_file(repo.root.join("Tests/StoreTests/CheckoutTests.swift")).unwrap();
    raw(&repo, "Sources/Core/State.swift", "public func state() -> Int {\n    7\n}\n");
    raw(&repo, "Tests/StoreTests/StateTests.swift", "import XCTest\nimport Core\n\nfinal class StateTests: XCTestCase {\n    \
        func testState() { XCTAssertEqual(state(), 7) }\n}\n");
    repo.commit();
    repo.index();
    raw(&repo, "Sources/Core/State.swift", "public func state() -> Int {\n    3 + 4\n}\n");
    let plan = checked(repo.cjin(&["prove", "--level", "rit", "--plan", "--base", "HEAD"]).output().unwrap(), 0);
    assert!(!plan.contains("repo rit: no test"), "{plan}");
    assert!(plan.contains("repo rit: not yet known") && plan.contains("Tests/StoreTests/StateTests.swift"), "{plan}");
    raw(&repo, "Sources/Core/State.swift", "public func state() -> Int {\n    return \"seven\"\n}\n");
    let proved = checked(repo.cjin(&["prove", "--level", "rit", "--base", "HEAD"]).output().unwrap(), 3);
    assert!(proved.contains("the Swift build of the tests"), "{proved}");
    let refused = checked(repo.cjin(&["prove", "--level", "rit", "--plan", "--base", "HEAD"]).output().unwrap(), 3);
    assert!(refused.contains("its tests cannot be known: the last listing of sw:"), "{refused}");
    assert!(!refused.contains("repo rit: no test"), "{refused}");
}
