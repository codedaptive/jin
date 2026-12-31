// codechi:test rit
//! The k12 review's Cargo items, and trial 3's `init --undeclared` on ting, met through the `cjin` command on small
//! repositories indexed by Ting.

use super::fixture::{checked, run, Repo};
use std::fs;
use std::process::Command;

/// Writes `text` to `file` as it is, with no declaration line added.
pub(super) fn raw(repo: &Repo, file: &str, text: &str) {
    let path = repo.root.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// Adds a zone named `name` holding `paths` to the fixture's `jin.toml`.
pub(super) fn zone(repo: &Repo, name: &str, paths: &[&str]) {
    let text = fs::read_to_string(repo.root.join("jin.toml")).unwrap();
    raw(repo, "jin.toml", &format!("{text}\n[[zone]]\nname = \"{name}\"\npaths = {paths:?}\n"));
}

pub(super) fn plan(repo: &Repo) -> String {
    checked(repo.cjin(&["prove", "--level", "zut", "--plan"]).output().unwrap(), 0)
}

pub(super) fn would_run(text: &str, file: &str) -> bool {
    text.lines().any(|l| l.starts_with("would run") && l.contains(file))
}

#[test]
fn item_2_an_example_or_a_program_the_harness_does_not_link_picks_no_test() {
    let repo = Repo::cargo(&["crates/a"], "");
    raw(&repo, "crates/a/src/lib.rs", "pub fn one() -> i32 {\n    1\n}\n");
    raw(&repo, "crates/a/src/bin/tool.rs", "fn main() {\n    println!(\"{}\", a::one());\n}\n");
    raw(&repo, "crates/a/examples/demo.rs", "fn main() {\n    println!(\"{}\", a::one());\n}\n");
    repo.write("crates/a/tests/one.rs", "#[test]\nfn one_is_one() {\n    assert_eq!(a::one(), 1);\n}\n");
    zone(&repo, "a", &["crates/a"]);
    repo.commit();
    repo.text(&["prove", "--level", "zut", "--full", "--because", "first"], 0);
    raw(&repo, "crates/a/examples/demo.rs", "fn main() {\n    println!(\"{}\", a::one() + 0);\n}\n");
    let text = plan(&repo);
    assert!(!would_run(&text, "crates/a/tests/one.rs") && !text.contains("one_is_one"), "an example the harness does not link picked its test: {text}");
    raw(&repo, "crates/a/src/bin/tool.rs", "fn main() {\n    println!(\"{}\", a::one() + 0);\n}\n");
    let text = plan(&repo);
    assert!(!would_run(&text, "crates/a/tests/one.rs") && !text.contains("one_is_one"), "a program the test never starts picked it: {text}");
    raw(&repo, "crates/a/src/lib.rs", "pub fn one() -> i32 {\n    2 - 1\n}\n");
    let text = plan(&repo);
    assert!(would_run(&text, "crates/a/tests/one.rs"), "an edit to the library the harness links picked nothing: {text}");
}

#[test]
fn item_3_a_reported_failure_is_kept_when_the_program_it_started_cannot_be_built() {
    let repo = Repo::cargo(&["crates/a"], "");
    raw(&repo, "Cargo.toml", "[workspace]\nresolver='2'\nmembers=[\"crates/a\", \"tools/helper\"]\n");
    repo.package("tools/helper", "");
    raw(&repo, "tools/helper/src/main.rs", "fn main() {\n    println!(\"helper\");\n}\n");
    raw(&repo, "crates/a/src/lib.rs", "pub fn one() -> i32 {\n    1\n}\n");
    raw(&repo, "tools/notes.txt", "tracked beside the helper\n");
    let helper = repo.target.join("debug/helper");
    repo.write("crates/a/tests/starts.rs", &format!(
        "#[test]\nfn starts_the_helper_and_fails() {{\n    std::process::Command::new({helper:?}).output().unwrap();\n    \
         assert_eq!(a::one(), 2, \"the failure\");\n}}\n"
    ));
    zone(&repo, "a", &["crates/a", "tools"]);
    repo.commit();
    let mut build = Command::new(env!("CARGO"));
    for (var, value) in [("RUSTUP_HOME", option_env!("RUSTUP_HOME")), ("RUSTUP_TOOLCHAIN", option_env!("RUSTUP_TOOLCHAIN"))] {
        if let Some(value) = value {
            build.env(var, value);
        }
    }
    build.current_dir(&repo.root).env("CARGO_TARGET_DIR", &repo.target).args(["build", "--offline", "-p", "helper"]);
    run(&mut build, 0);
    assert!(helper.is_file(), "{}", helper.display());
    raw(&repo, "tools/helper/src/main.rs", "fn main() {\n    this is not rust\n}\n");
    repo.commit();
    let proved = |args: &[&str]| -> serde_json::Value {
        let out = repo.cjin(args).output().unwrap();
        serde_json::from_slice(&out.stdout)
            .unwrap_or_else(|e| panic!("{e}: {}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
    };
    let ours = |report: &serde_json::Value| report["tests"].as_array().into_iter().flatten()
        .find(|t| t["test"].as_str().is_some_and(|id| id.ends_with("starts_the_helper_and_fails"))).cloned();
    let named = |report: &serde_json::Value, line: &str| report["findings"].as_array().into_iter().flatten().any(|f| f.as_str() == Some(line));
    let report = proved(&["prove", "--level", "zut", "--full", "--because", "first", "--json"]);
    let first = ours(&report).unwrap_or_else(|| panic!("the reported failure was lost: {report}"));
    assert_eq!(first["outcome"], "fail", "the reported failure was lost: {report}");
    let id = first["test"].as_str().unwrap();
    let not_known = format!("tools/helper/bin/helper (inputs not known): results cover every tracked file for {id}");
    assert!(named(&report, &not_known), "the program was not named with inputs not known: {report}");
    raw(&repo, "tools/notes.txt", "edited beside the helper\n");
    let text = plan(&repo);
    assert!(text.contains("its stored result was built from tools/notes.txt"), "the kept failure does not cover every tracked file: {text}");
    raw(&repo, "tools/notes.txt", "tracked beside the helper\n");
    raw(&repo, "tools/helper/src/main.rs", "fn main() {\n    this is still not rust\n}\n");
    let text = plan(&repo);
    assert!(text.contains("its stored result was built from tools/helper/src/main.rs"), "the failure was kept without what the program was built from: {text}");
    assert!(!text.contains("no runner lists tests for it"), "a changed .rs a stored result was built from named no-runner: {text}");
    let report = proved(&["prove", "--level", "zut", "--json"]);
    assert!(report["fault"].is_null(), "{report}");
    let again = ours(&report).unwrap_or_else(|| panic!("the stale failure did not run: {report}"));
    assert_eq!(again["outcome"], "fail", "{report}");
    assert_eq!(again["answered"], false, "the stale failure was answered from the store: {report}");
    assert_ne!(again["result_id"], first["result_id"], "{report}");
    assert!(named(&report, &not_known), "the rerun failure was not kept with inputs not known: {report}");
}

/// Trial 3, refusal 4: on ting, `init --undeclared` listed three files that are not tests. Each held a function
/// bearing the name of a test a macro made: a free function in the package's library (`answer_symbol.rs`,
/// `answer_symbols_in.rs`), which the test's harness is not compiled from, and a method of a helper type in the
/// harness's own folder (`search_index.rs`), which no test can be. They are not listed; the test files are.
#[test]
fn item_5_init_undeclared_lists_no_file_whose_function_only_shares_a_test_name() {
    let repo = Repo::cargo(&["crates/symbol", "crates/tessera"], "");
    let rows = "macro_rules! rows {\n    ($($name:ident: $arg:expr),+ $(,)?) => {\n        $(#[test]\n        fn $name() {\n            \
        check($arg);\n        })+\n    };\n}\n";
    raw(&repo, "crates/symbol/src/lib.rs", "pub mod handlers;\n");
    raw(&repo, "crates/symbol/src/handlers/mod.rs", "pub mod xiu_symbol;\n");
    raw(&repo, "crates/symbol/src/handlers/xiu_symbol/mod.rs", "mod answer_symbol;\npub(crate) mod answer_symbols_in;\n\
        pub use answer_symbol::answer_symbol;\npub use answer_symbols_in::answer_symbols_in;\n\n#[cfg(test)]\nmod answer_symbols_in_tests;\n");
    raw(&repo, "crates/symbol/src/handlers/xiu_symbol/answer_symbol.rs",
        "pub fn answer_symbol(query: &str) -> bool {\n    not_indexed(query)\n}\n\nfn not_indexed(query: &str) -> bool {\n    query.is_empty()\n}\n");
    raw(&repo, "crates/symbol/src/handlers/xiu_symbol/answer_symbols_in.rs",
        "pub fn answer_symbols_in(file: &str) -> String {\n    no_file(file)\n}\n\npub(crate) fn no_file(file: &str) -> String {\n    format!(\"no {file}\")\n}\n");
    raw(&repo, "crates/symbol/src/handlers/xiu_symbol/answer_symbols_in_tests.rs",
        "use super::answer_symbols_in::no_file;\n\n#[test]\nfn zit_no_file_names_the_file() {\n    assert_eq!(no_file(\"a\"), \"no a\");\n}\n");
    raw(&repo, "crates/symbol/tests/tool_symbol/main.rs", "mod xiu_symbol;\n");
    raw(&repo, "crates/symbol/tests/tool_symbol/xiu_symbol.rs", &format!(
        "mod zit_symbol_answers {{\n    fn check(query: &str) {{\n        let _ = symbol::handlers::xiu_symbol::answer_symbol(query);\n    }}\n\n{rows}\n    \
         rows! {{\n        not_indexed: \"\",\n        no_file: \"src/missing.rs\",\n    }}\n}}\n"
    ));
    raw(&repo, "crates/tessera/src/lib.rs", "pub fn target() -> i32 {\n    1\n}\n");
    raw(&repo, "crates/tessera/tests/tools/main.rs", "mod search_index;\nmod tool_index_state_all;\n");
    raw(&repo, "crates/tessera/tests/tools/search_index.rs", "pub struct SearchIndex;\n\nimpl SearchIndex {\n    \
        pub fn search(&self, query: &str) -> usize {\n        query.len()\n    }\n}\n");
    raw(&repo, "crates/tessera/tests/tools/tool_index_state_all.rs", &format!(
        "use crate::search_index::SearchIndex;\n\nmod zit_index_state_all_answers_end_with_index_lines {{\n    use super::*;\n\n    \
         fn check(query: &str) {{\n        assert_eq!(SearchIndex.search(query), query.len() + tessera::target() as usize - 1);\n    }}\n\n{rows}\n    \
         rows! {{\n        search: \"target\",\n        grep: \"marker\",\n    }}\n}}\n"
    ));
    zone(&repo, "symbol", &["crates/symbol"]);
    zone(&repo, "tessera", &["crates/tessera"]);
    repo.commit();
    repo.index();
    let lines = checked(repo.cjin(&["init", "--undeclared"]).output().unwrap(), 0);
    for product in ["answer_symbol.rs", "answer_symbols_in.rs", "search_index.rs"] {
        assert!(!lines.lines().any(|l| l.contains(&format!("/{product}\t"))), "{product} is listed as a test file: {lines}");
    }
    for test in ["answer_symbols_in_tests.rs", "tests/tool_symbol/xiu_symbol.rs", "tests/tools/tool_index_state_all.rs"] {
        assert!(lines.lines().any(|l| l.contains(&format!("{test}\t"))), "{test} is not listed: {lines}");
    }
}
