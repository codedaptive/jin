//! Change one input behind a linked library, keeping the test itself untouched.

use super::*;

const LEAF: &str = "pub const N: usize = 1;";

fn linked(manifest: &str, library: &str) -> Repo {
    let repo = Rust.repo();
    repo.package("suite", "[dependencies]\nlinked={path='../linked'}");
    repo.package("linked", manifest);
    repo.write("linked/src/lib.rs", library);
    Rust.add(&repo, "link", "assert!(linked::N > 0);", "");
    repo
}

fn change(repo: &Repo, path: &str, after: &str) {
    repo.record(1);
    repo.write(path, after);
    repo.prove(1, &[&Rust.id("link")]);
}

#[test]
fn transitive_local_library_changes_rerun_the_test() {
    let repo = linked("[dependencies]\nleaf={path='../leaf'}", "pub const N: usize = leaf::N;");
    repo.package("leaf", "");
    repo.write("leaf/src/lib.rs", LEAF);
    change(&repo, "leaf/src/lib.rs", "pub const N: usize = 2;");
}

#[test]
fn changing_a_build_only_dependency_reruns_the_test() {
    let repo = linked(
        "[build-dependencies]\nleaf={path='../leaf'}",
        r#"pub const N: usize = include!(concat!(env!("OUT_DIR"), "/n.rs"));"#,
    );
    repo.package("leaf", "");
    repo.write("leaf/src/lib.rs", LEAF);
    repo.write(
        "linked/build.rs",
        r#"fn main() {
        let dir = std::env::var("OUT_DIR").unwrap();
        std::fs::write(format!("{dir}/n.rs"), leaf::N.to_string()).unwrap();
    }"#,
    );
    change(&repo, "leaf/src/lib.rs", "pub const N: usize = 3;");
}

#[test]
fn changing_a_procedural_macro_reruns_the_test() {
    let repo = linked(
        "[dependencies]\nexpand={path='../expand'}",
        "pub const N: usize = expand::number!();",
    );
    repo.package("expand", "[lib]\nproc-macro=true");
    let source = r#"use proc_macro::TokenStream;
#[proc_macro] pub fn number(_: TokenStream) -> TokenStream { "1".parse().unwrap() }"#;
    repo.write("expand/src/lib.rs", source);
    change(&repo, "expand/src/lib.rs", &source.replace('1', "2"));
}

#[test]
fn changing_included_documentation_reruns_the_linked_test() {
    let repo = linked("", "#![doc = include_str!(\"../guide.md\")]\npub const N: usize = 1;");
    repo.write("linked/guide.md", "First edition");
    change(&repo, "linked/guide.md", "Second edition");
}

#[test]
fn outside_path_dependency_changes_rerun_the_linked_test() {
    let repo = linked(
        "[dependencies]\nleaf={path='../../leaf'}",
        "pub const N: usize = leaf::N;",
    );
    repo.package("../leaf", "");
    repo.write("../leaf/src/lib.rs", LEAF);
    repo.record(1);
    repo.write("../leaf/src/lib.rs", "pub const N: usize = 4;");
    let ordinary = repo.cjin(&["prove"]).output().unwrap();
    let report = repo.json(
        &["prove", "--tool-changed", "--because", "edited local path dependency"],
        0,
    );
    let refusal = fixture::checked(ordinary, 3);
    assert!(refusal.contains("--tool-changed"), "{refusal}");
    report::counts(&report, 1, 1);
    assert_eq!(report::test(&report, &Rust.id("link"))["answered"], false, "{report}");
}

#[test]
fn three_includes_track_each_input_and_ignore_the_fourth() {
    let repo = Rust.repo();
    for name in ["a", "b", "c", "d"] {
        repo.write(
            &format!("suite/src/{name}.rs"),
            &format!("const {}: u8 = 1;", name.to_uppercase()),
        );
    }
    repo.write(
        "suite/tests/three.rs",
        r#"include!("../src/a.rs");
include!("../src/b.rs");
include!("../src/c.rs");
#[test] fn test_three() { assert!(A+B+C > 0); }"#,
    );
    repo.record(1);
    repo.write("suite/src/d.rs", "const D: u8 = 2;");
    repo.prove(1, &[]);
    for name in ["a", "b", "c"] {
        repo.write(
            &format!("suite/src/{name}.rs"),
            &format!("const {}: u8 = 2;", name.to_uppercase()),
        );
        repo.prove(1, &[&Rust.id("three")]);
    }
}
