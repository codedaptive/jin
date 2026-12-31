// codechi:test validation
//! The k10 review's items met through the `cjin` command, on small repositories indexed by Ting.

use super::fixture::Repo;
use std::fs;

/// Writes `text` to `file` as it is, with no declaration line added.
fn raw(repo: &Repo, file: &str, text: &str) {
    let path = repo.root.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// Item 4 (ruling 58): where a Cargo test is declared is asked of Ting, not guessed from its module path. A unit-test
/// module kept in a file of its own by `#[path]` is that file's: its tests run as the tests of the file that declares
/// their level, never as tests written in product code, and the file is not refused as one the runner lists no test in.
#[test]
fn a_cargo_test_module_kept_by_path_is_placed_where_ting_says() {
    let repo = Repo::cargo(&["crates/a"], "");
    raw(&repo, "crates/a/src/lib.rs", "pub fn one() -> i32 {\n    1\n}\n\n#[cfg(test)]\n#[path = \"lib_checks.rs\"]\nmod tests;\n");
    raw(&repo, "crates/a/src/lib_checks.rs", "// codechi:test zut\nuse super::*;\n\n#[test]\nfn one_is_one() {\n    assert_eq!(one(), 1);\n}\n");
    let report = repo.record(1);
    let text = report.to_string();
    assert!(!text.contains("inside product code"), "the test was placed in lib.rs: {report}");
    assert!(!text.contains("the runner lists no test in it"), "{report}");
}
