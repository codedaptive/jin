// codechi:test rit
//! The k11 review's Cargo and Swift items met through the `cjin` command, on small repositories indexed by Ting; and
//! the Cargo placements met on the way while proving ting (trial 2, item 1).

use super::fixture::{checked, Repo};
use std::fs;

/// Writes `text` to `file` as it is, with no declaration line added.
fn raw(repo: &Repo, file: &str, text: &str) {
    let path = repo.root.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// Ruling 79 (k11 review): what a Cargo test is built from is what the compiler read: editing the package's README
/// picks no test.
#[test]
fn r79_a_package_readme_never_picks_its_tests() {
    let repo = Repo::cargo(&["crates/a"], "");
    raw(&repo, "crates/a/src/lib.rs", "pub fn one() -> i32 {\n    1\n}\n");
    raw(&repo, "crates/a/README.md", "# a\n");
    repo.write("crates/a/tests/one.rs", "#[test]\nfn one_is_one() {\n    assert_eq!(a::one(), 1);\n}\n");
    raw(&repo, "jin.toml", &format!("{}\n[[zone]]\nname = \"a\"\npaths = [\"crates/a\"]\n", fs::read_to_string(repo.root.join("jin.toml")).unwrap()));
    repo.commit();
    repo.text(&["prove", "--level", "zut", "--full", "--because", "first"], 0);
    raw(&repo, "crates/a/README.md", "# a\n\nOne function.\n");
    let plan = checked(repo.cjin(&["prove", "--level", "zut", "--plan"]).output().unwrap(), 0);
    assert!(!plan.contains("one_is_one"), "the README picked a test: {plan}");
    raw(&repo, "crates/a/src/lib.rs", "pub fn one() -> i32 {\n    2 - 1\n}\n");
    let plan = checked(repo.cjin(&["prove", "--level", "zut", "--plan"]).output().unwrap(), 0);
    assert!(plan.contains("one_is_one"), "an edit the compiler reads picked nothing: {plan}");
}

/// k11 review, Cargo: a program the test starts (the package's binary) is recorded as what the test is built from,
/// never as a file it read.
#[test]
fn a_program_a_cargo_test_starts_is_what_it_is_built_from() {
    let repo = Repo::cargo(&["crates/a"], "");
    raw(&repo, "crates/a/src/main.rs", "fn main() {\n    println!(\"hello\");\n}\n");
    repo.write("crates/a/tests/runs.rs", "#[test]\nfn the_binary_says_hello() {\n    let out = std::process::Command::new(env!(\"CARGO_BIN_EXE_a\")).output().unwrap();\n    \
        assert_eq!(String::from_utf8_lossy(&out.stdout), \"hello\\n\");\n}\n");
    raw(&repo, "jin.toml", &format!("{}\n[[zone]]\nname = \"a\"\npaths = [\"crates/a\"]\n", fs::read_to_string(repo.root.join("jin.toml")).unwrap()));
    repo.commit();
    repo.text(&["prove", "--level", "zut", "--full", "--because", "first"], 0);
    raw(&repo, "crates/a/src/main.rs", "fn main() {\n    println!(\"{}\", \"hello\");\n}\n");
    let plan = checked(repo.cjin(&["prove", "--level", "zut", "--plan"]).output().unwrap(), 0);
    assert!(plan.contains("its stored result was built from crates/a/src/main.rs"), "{plan}");
    assert!(!plan.contains("an earlier run read crates/a/src/main.rs"), "{plan}");
}

/// k11 review, Cargo (ruling 73): a failure libtest reported is kept though the run also started a program Jin had
/// not seen: here every run starts another of the package's binaries, so learning never ends, and the failure is
/// stored all the same.
#[test]
fn a_reported_failure_is_kept_when_the_run_started_a_new_program() {
    let repo = Repo::cargo(&["crates/a"], "");
    let counter = repo.root.parent().unwrap().join("runs");
    let mut manifest = fs::read_to_string(repo.root.join("crates/a/Cargo.toml")).unwrap();
    for n in 0..6 {
        manifest.push_str(&format!("\n[[bin]]\nname = \"b{n}\"\npath = \"src/b{n}.rs\"\n"));
        raw(&repo, &format!("crates/a/src/b{n}.rs"), &format!("fn main() {{\n    println!(\"{n}\");\n}}\n"));
    }
    raw(&repo, "crates/a/Cargo.toml", &manifest);
    raw(&repo, "crates/a/src/lib.rs", "pub fn one() -> i32 {\n    1\n}\n");
    let bins: Vec<String> = (0..6).map(|n| format!("env!(\"CARGO_BIN_EXE_b{n}\")")).collect();
    repo.write("crates/a/tests/starts.rs", &format!(
        "#[test]\nfn starts_another_binary_and_fails() {{\n    let path = {counter:?};\n    \
         let n: usize = std::fs::read_to_string(path).ok().and_then(|t| t.trim().parse().ok()).unwrap_or(0);\n    \
         std::fs::write(path, (n + 1).to_string()).unwrap();\n    let bins = [{}];\n    \
         std::process::Command::new(bins[n % 6]).output().unwrap();\n    assert_eq!(a::one(), 2, \"the failure\");\n}}\n",
        bins.join(", ")
    ));
    raw(&repo, "jin.toml", &format!("{}\n[[zone]]\nname = \"a\"\npaths = [\"crates/a\"]\n", fs::read_to_string(repo.root.join("jin.toml")).unwrap()));
    repo.commit();
    let out = repo.cjin(&["prove", "--level", "zut", "--full", "--because", "first", "--json"]).output().unwrap();
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    let tests = report["tests"].as_array().cloned().unwrap_or_default();
    let ours = tests.iter().find(|t| t["test"].as_str().is_some_and(|id| id.ends_with("starts_another_binary_and_fails")));
    assert_eq!(ours.map(|t| t["outcome"].clone()), Some(serde_json::json!("fail")), "the reported failure was not stored: {report}");
}

/// k11 review, Swift: which files a target is built from is SwiftPM's choice among the files of its folder, so a source
/// added there picks the tests built from that target, though no test uses it yet.
#[test]
fn a_swift_source_added_to_a_target_picks_the_tests_built_from_it() {
    let repo = super::swift::package(super::swift::ZONES);
    repo.full(0);
    raw(&repo, "Sources/Core/Round.swift", "public func round(_ cents: Int) -> Int {\n    cents / 100 * 100\n}\n");
    repo.git(&["add", "-A"]);
    let plan = checked(repo.cjin(&["prove", "--level", "zut", "--plan"]).output().unwrap(), 0);
    assert!(plan.contains("CoreTests.PriceTests/testCents") && plan.contains("Sources/Core/Round.swift was added there or removed"), "{plan}");
}

/// Item 1, met on the way (ruling 58): ting's packages hold tests Ting places only by what was compiled: a test module
/// mounted by `#[path]` from a folder outside the package (its `kernel`), and tests a macro made from a table of short
/// names (`r`, `s`) written in many files. Each is placed in the file it is written in, and the listing is complete.
#[test]
fn item_1_tests_mounted_from_outside_the_package_or_made_from_a_table_are_placed() {
    let repo = Repo::cargo(&["crates/a"], "");
    raw(&repo, "crates/a/src/lib.rs", "pub fn one() -> i32 {\n    1\n}\n\n#[cfg(test)]\n#[path = \"../../../shared/extra_tests.rs\"]\nmod extra_tests;\n");
    raw(&repo, "shared/extra_tests.rs", "// codechi:test zut\nuse super::*;\n\n#[test]\nfn one_from_outside() {\n    assert_eq!(one(), 1);\n}\n");
    repo.write("crates/a/tests/table.rs", "macro_rules! cases {\n    ($($name:ident => $v:expr),*) => {\n        $(#[test]\n        fn $name() {\n            \
        assert!($v > 0);\n        })*\n    };\n}\n\ncases!(r => 1, s => 2);\n");
    for n in 0..3 {
        raw(&repo, &format!("crates/a/src/w{n}.rs"), "pub fn f() -> i32 {\n    let r = 1;\n    let s = 2;\n    r + s\n}\n");
    }
    raw(&repo, "crates/a/src/lib.rs", &format!("{}pub mod w0;\npub mod w1;\npub mod w2;\n",
        fs::read_to_string(repo.root.join("crates/a/src/lib.rs")).unwrap()));
    raw(&repo, "jin.toml", &format!("{}\n[[zone]]\nname = \"a\"\npaths = [\"crates/a\", \"shared\"]\n", fs::read_to_string(repo.root.join("jin.toml")).unwrap()));
    repo.commit();
    let report = repo.json(&["prove", "--level", "zut", "--full", "--because", "first"], 0);
    let ran: Vec<&str> = report["tests"].as_array().unwrap().iter().filter_map(|t| t["test"].as_str()).collect();
    for name in ["one_from_outside", "table::r", "table::s"] {
        assert!(ran.iter().any(|id| id.ends_with(name)), "{name} did not run: {report}");
    }
}
