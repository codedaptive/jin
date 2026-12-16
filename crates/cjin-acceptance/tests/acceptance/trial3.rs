// codechi:test rit
//! Trial 3 (TRIAL-3.md): each refusal or wrong behaviour the tester met, done again on a small repository of the same
//! kind, with what rulings 83 to 85 say must happen instead.

use super::fixture::{checked, Repo};
use std::fs;
use std::path::PathBuf;

/// Writes `text` to `file` as it is, with no declaration line added.
fn raw(repo: &Repo, file: &str, text: &str) {
    let path = repo.root.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A pytest repository: `shop/cart.py` and `count` test files under `tests/` (each one test using it), declaring zut
/// when `declared`, and a zone `shop` holding both folders.
fn shop(count: usize, declared: bool) -> Repo {
    let repo = Repo::new("[[runner]]\nname='py'\nkind='pytest'\nprogram='/opt/homebrew/bin/python3'\nroots=['tests']\n\n[[zone]]\nname='shop'\npaths=['shop', 'tests']\n");
    repo.write("pytest.ini", "[pytest]\naddopts = --disable-plugin-autoload --assert=plain\n");
    raw(&repo, "shop/__init__.py", "");
    raw(&repo, "shop/cart.py", "def total(prices):\n    return sum(prices)\n");
    for n in 0..count {
        let header = if declared { "# codechi:test zut\n" } else { "" };
        raw(&repo, &format!("tests/test_cart{n}.py"), &format!("{header}from shop.cart import total\n\n\ndef test_total{n}():\n    assert total([{n}, 1]) == {n} + 1\n"));
    }
    repo
}

/// A folder holding a `git` that logs each call it is given, one line each, then runs git; and the log.
fn counting_git(repo: &Repo) -> (PathBuf, PathBuf) {
    let dir = repo.root.parent().unwrap().join("counting-git");
    fs::create_dir_all(&dir).unwrap();
    let log = dir.join("calls.log");
    let real = String::from_utf8(std::process::Command::new("/bin/sh").args(["-c", "command -v git"]).output().unwrap().stdout).unwrap();
    fs::write(dir.join("git"), format!("#!/bin/sh\necho \"$*\" >> '{}'\nexec '{}' \"$@\"\n", log.display(), real.trim())).unwrap();
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(dir.join("git"), fs::Permissions::from_mode(0o755)).unwrap();
    (dir, log)
}

/// Item 3 (ruling 83): with the default base before the declaration commit, the ruling-75 check reads the earlier
/// bytes of the test files that differ in one git process, not one per file, and the plan selects nothing.
#[test]
fn item_3_the_declaration_check_reads_the_changed_test_files_in_one_batch() {
    let repo = shop(12, false);
    repo.commit();
    repo.git(&["branch", "upstream"]);
    repo.git(&["branch", "--set-upstream-to=upstream"]);
    for n in 0..12 {
        let file = repo.root.join(format!("tests/test_cart{n}.py"));
        let text = fs::read_to_string(&file).unwrap();
        fs::write(file, format!("# codechi:test zut\n{text}")).unwrap();
    }
    repo.commit();
    repo.index();
    let (dir, log) = counting_git(&repo);
    let path = format!("{}:{}", dir.display(), std::env::var("PATH").unwrap_or_default());
    let plan = checked(repo.cjin(&["prove", "--level", "zut", "--plan"]).env("PATH", path).output().unwrap(), 0);
    assert!(!plan.contains("tests/test_cart"), "{plan}");
    let calls = fs::read_to_string(&log).unwrap_or_default();
    let cat: Vec<&str> = calls.lines().filter(|l| l.contains("cat-file")).collect();
    assert!(cat.len() <= 1 && cat.iter().all(|l| l.contains("--batch")), "one git process per file: {cat:?}");
}

/// Item 5 (ruling 84): a declaration written after code (here `#![cfg(unix)]`, as the tester's apply script put it)
/// is not one: the refusal says on which line the text is and that it must come before any code, and `init
/// --undeclared` says where its lines go.
#[test]
fn item_5_a_declaration_after_code_is_refused_with_its_line_number() {
    let repo = Repo::cargo(&["crates/a"], "");
    raw(&repo, "crates/a/src/lib.rs", "pub fn one() -> i32 {\n    1\n}\n");
    raw(&repo, "crates/a/tests/unix.rs", "#![cfg(unix)]\n// codechi:test zut\n\n#[test]\nfn one_is_one() {\n    assert_eq!(a::one(), 1);\n}\n");
    raw(&repo, "crates/a/tests/other.rs", "#[test]\nfn one_is_still_one() {\n    assert_eq!(a::one(), 1);\n}\n");
    raw(&repo, "jin.toml", &format!("{}\n[[zone]]\nname = \"a\"\npaths = [\"crates/a\"]\n", fs::read_to_string(repo.root.join("jin.toml")).unwrap()));
    repo.commit();
    repo.index();
    let lines = checked(repo.cjin(&["init", "--undeclared"]).output().unwrap(), 0);
    assert!(lines.contains("crates/a/tests/other.rs\t// codechi:test"), "{lines}");
    assert!(lines.contains("before any code"), "init --undeclared does not say where the line goes: {lines}");
    raw(&repo, "crates/a/src/lib.rs", "pub fn one() -> i32 {\n    2 - 1\n}\n");
    let text = checked(repo.cjin(&["prove", "--level", "zut", "--base", "HEAD"]).output().unwrap(), 3);
    assert!(text.contains("crates/a/tests/unix.rs declares no level"), "{text}");
    assert!(text.contains("It holds codechi:test on line 2") && text.contains("must come before any code"), "{text}");
}

/// Item 6: a plan that prints no size line never ends by pointing at one.
#[test]
fn item_6_a_plan_with_no_size_line_does_not_point_at_one() {
    let repo = shop(1, true);
    repo.commit();
    let output = repo.cjin(&["prove", "--level", "zut", "--plan", "--base", "HEAD"]).output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let plan = checked(output, 0);
    assert!(!plan.contains("size:"), "{plan}");
    let last = stdout.trim_end().lines().last().unwrap_or_default();
    assert!(!last.contains("size line"), "{plan}");
    assert!(last.contains("nothing would run"), "{plan}");
}

/// The table's leftover (ruling 18): a plan reaching a Rust test module file of its own that declares no level
/// refuses with the line to add, as the proof does; it never says its tests would run and exits 0.
#[test]
fn a_plan_reaching_an_undeclared_test_module_file_refuses_with_its_line() {
    let repo = Repo::cargo(&["crates/a"], "");
    raw(&repo, "crates/a/src/lib.rs", "pub mod ws;\n");
    raw(&repo, "crates/a/src/ws.rs", "pub fn space(c: char) -> bool {\n    c == ' '\n}\n\n#[cfg(test)]\n#[path = \"ws_tests.rs\"]\nmod ws_tests;\n");
    raw(&repo, "crates/a/src/ws_tests.rs", "use super::*;\n\n#[test]\nfn a_space_is_space() {\n    assert!(space(' '));\n}\n");
    raw(&repo, "jin.toml", &format!("{}\n[[zone]]\nname = \"a\"\npaths = [\"crates/a\"]\n", fs::read_to_string(repo.root.join("jin.toml")).unwrap()));
    repo.commit();
    raw(&repo, "crates/a/src/ws.rs", "pub fn space(c: char) -> bool {\n    c == ' ' || c == '\\t'\n}\n\n#[cfg(test)]\n#[path = \"ws_tests.rs\"]\nmod ws_tests;\n");
    let plan = checked(repo.cjin(&["prove", "--level", "zut", "--plan", "--base", "HEAD"]).output().unwrap(), 3);
    assert!(plan.contains("crates/a/src/ws_tests.rs declares no level. Add this line on its first lines, before any code"), "{plan}");
    assert!(!plan.lines().any(|l| l.starts_with("would run") && l.contains("ws_tests.rs")), "{plan}");
}

/// Ruling 85: a run answered by a receipt says so in its last line, the receipt's tests counted as answered.
#[test]
fn r85_a_run_held_by_a_receipt_counts_its_tests_as_answered() {
    let repo = shop(2, true);
    repo.commit();
    raw(&repo, "shop/cart.py", "def total(prices):\n    return sum(list(prices))\n");
    let first = checked(repo.cjin(&["prove", "--level", "zut", "--base", "HEAD"]).output().unwrap(), 0);
    assert!(first.contains("2 ran"), "{first}");
    let output = repo.cjin(&["prove", "--level", "zut", "--base", "HEAD"]).output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let again = checked(output, 0);
    assert!(again.contains("held zone:shop zut"), "{again}");
    let last = stdout.trim_end().lines().last().unwrap_or_default();
    assert!(last.starts_with("2 tests: 2 answered (2 by receipt), 0 ran"), "{again}");
}

/// Item 2 (ruling 81): Swift Testing tests in a struct, in a file holding a `#"""` raw string, as in moot-core, where
/// Ting indexes the tests as free functions and so cannot place them. `init` lists the package all the same, and a
/// change the test target is built from runs them as tests of their target as a whole, the count said once.
#[test]
fn item_2_a_test_ting_cannot_place_does_not_stop_the_listing() {
    let repo = super::swift::package(super::swift::ZONES);
    repo.write("Tests/ShopTests/PassageTests.swift", PASSAGES);
    repo.commit();
    repo.index();
    let init = checked(repo.cjin(&["init"]).output().unwrap(), 0);
    assert!(!init.contains("Ting places no declaration"), "{init}");
    repo.write("Sources/Shop/Cart.swift", "import Core\n\npublic func total(_ items: [Int]) -> Int {\n    items.map { cents($0) }.reduce(0, +)\n}\n");
    let run = checked(repo.cjin(&["prove", "--level", "zut", "--base", "HEAD"]).output().unwrap(), 0);
    for name in ["PassageTests/explicitFirst()", "PassageTests/sampleKept()"] {
        assert!(run.lines().any(|l| l.starts_with("ran pass") && l.contains(name)), "{name}: {run}");
    }
    assert!(run.contains("sw:Tests/ShopTests/::ShopTests.PassageTests/explicitFirst()"), "placed by Ting after all: {run}");
    assert!(run.contains("Ting could not place 2 listed tests") && run.contains("Ting's index, not the repository"), "{run}");
}

/// A Swift Testing suite shaped like moot-core's `PassageViewsTests.swift`: an `@Suite` struct with a nested type, its
/// tests, and a `#"""` raw string of JSON at its end holding `"#`, after which Ting indexes the tests as free functions.
pub(super) const PASSAGES: &str = r####"// codechi:test zut
import Testing
import Foundation
@testable import Shop

@Suite("Passages")
struct PassageTests {
    private struct Row: Decodable {
        let body: String; let budget: Int
    }
    @Test func explicitFirst() throws {
        #expect(total([1]) == 100)
    }
    @Test func sampleKept() throws {
        let rows = try JSONDecoder().decode([Row].self, from: Data(Self.oracle.utf8))
        #expect(rows.count == 2)
    }
    // Frozen from a reference file.
    private static let oracle = #"""
[
{"body":"# A\n\ntext","budget":10},
{"body":" \r\n\t","budget":1}
]
"""#
}
"####;
