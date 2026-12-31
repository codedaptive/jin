// codechi:test validation
//! The k13 review's Cargo items, met through the `cjin` command on small repositories.

use super::fixture::Repo;
use super::review_k12_cargo::{plan, raw, would_run, zone};

const HELPER: &str = "pub fn two() -> i32 {\n    2\n}\n";
const LIB: &str = "pub fn one() -> i32 {\n    1\n}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn one_inline() {\n        \
    assert_eq!(super::one(), 1);\n    }\n}\n";

#[test]
fn item_1_each_harness_is_built_from_what_it_links_alone() {
    let repo = Repo::cargo(&["crates/a"], "");
    raw(&repo, "Cargo.toml", "[workspace]\nresolver='2'\nmembers=[\"crates/a\", \"crates/helper\"]\n");
    repo.package("crates/a", "[dev-dependencies]\nhelper = { path = \"../helper\" }");
    repo.package("crates/helper", "");
    raw(&repo, "crates/helper/src/lib.rs", HELPER);
    raw(&repo, "crates/a/src/lib.rs", LIB);
    repo.write("crates/a/tests/uses_helper.rs", "#[test]\nfn helper_is_two() {\n    assert_eq!(helper::two(), 2);\n}\n");
    repo.write("crates/a/tests/alone.rs", "#[test]\nfn needs_nothing() {\n    assert_eq!(1 + 1, 2);\n}\n");
    zone(&repo, "a", &["crates/a", "crates/helper"]);
    repo.commit();
    repo.text(&["prove", "--level", "zut", "--full", "--because", "first"], 0);
    raw(&repo, "crates/helper/src/lib.rs", "pub fn two() -> i32 {\n    1 + 1\n}\n");
    let text = plan(&repo);
    assert!(would_run(&text, "crates/a/tests/uses_helper.rs"), "an edit to the dev-dependency picked the test that links it not: {text}");
    assert!(!would_run(&text, "crates/a/src/lib.rs") && !text.contains("one_inline"), "an edit to a dev-dependency only an integration test links picked the library's own test: {text}");
    assert!(!would_run(&text, "crates/a/tests/alone.rs") && !text.contains("needs_nothing"), "an edit to a dev-dependency picked a test whose harness links nothing: {text}");
    raw(&repo, "crates/helper/src/lib.rs", HELPER);
    raw(&repo, "crates/a/src/lib.rs", &LIB.replace("    1\n}", "    2 - 1\n}"));
    let text = plan(&repo);
    assert!(would_run(&text, "crates/a/src/lib.rs"), "an edit to the library picked its own test not: {text}");
    assert!(!would_run(&text, "crates/a/tests/alone.rs") && !text.contains("needs_nothing"), "an edit to the library picked a test whose harness does not link it: {text}");
}
