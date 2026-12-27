// codechi:test validation
//! The k13 review's procedure items (REVIEW-k13.md, list one), through the `cjin` command on small repositories
//! indexed by Ting; each fails on the k13 code.

use super::fixture::{checked, Repo};
use super::on_path::on_path;
use super::review_k12_cargo::would_run;
use std::fs;

/// Writes `text` to `file` as it is, with no declaration line added.
fn raw(repo: &Repo, file: &str, text: &str) {
    let path = repo.root.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn shop() -> Repo {
    let repo = Repo::new(&format!(
        "[[runner]]\nname='py'\nkind='pytest'\nprogram='{}'\nroots=['tests']\n\n[[zone]]\nname='shop'\npaths=['shop', 'tests']\n",
        on_path("python3").display()
    ));
    repo.write("pytest.ini", "[pytest]\naddopts = --disable-plugin-autoload --assert=plain\n");
    raw(&repo, "shop/__init__.py", "");
    raw(&repo, "shop/cart.py", "def total(prices):\n    return sum(prices)\n");
    raw(&repo, "tests/test_cart.py", "# codechi:test zut\nfrom shop.cart import total\n\n\ndef test_total():\n    assert total([1, 2]) == 3\n");
    repo
}

/// A Cargo repository whose zone `a` holds package `crates/a`: a library and its declared integration test.
fn crate_a() -> Repo {
    let repo = Repo::cargo(&["crates/a"], "");
    raw(&repo, "crates/a/src/lib.rs", "pub fn one() -> i32 {\n    1\n}\n");
    repo.write("crates/a/tests/one.rs", "#[test]\nfn one_is_one() {\n    assert_eq!(a::one(), 1);\n}\n");
    let text = fs::read_to_string(repo.root.join("jin.toml")).unwrap();
    raw(&repo, "jin.toml", &format!("{text}\n[[zone]]\nname = \"a\"\npaths = [\"crates/a\"]\n"));
    repo
}

#[test]
fn item_1_an_undeclared_python_test_file_is_named_in_the_plan_and_runs() {
    let repo = shop();
    raw(&repo, "tests/test_loose.py", "from shop.cart import total\n\n\ndef test_loose():\n    assert total([2]) == 2\n");
    repo.commit();
    repo.text(&["prove", "--full", "--because", "first"], 0);
    raw(&repo, "shop/cart.py", "def total(prices):\n    return sum(list(prices))\n");
    let plan = checked(repo.cjin(&["prove", "--plan"]).output().unwrap(), 0);
    assert!(plan.contains("tests/test_loose.py declares no level. Add this line"), "{plan}");
    assert!(would_run(&plan, "tests/test_loose.py"), "{plan}");
    let proof = checked(repo.cjin(&["prove"]).output().unwrap(), 0);
    assert!(proof.contains("tests/test_loose.py declares no level. Add this line"), "{proof}");
    assert!(proof.lines().any(|l| l.starts_with("ran") && l.contains("test_loose")), "{proof}");
}

#[test]
fn item_1_an_undeclared_integration_test_file_is_named_and_runs() {
    let repo = crate_a();
    raw(&repo, "crates/a/tests/loose.rs", "#[test]\nfn loose_one() {\n    assert_eq!(a::one(), 1);\n}\n");
    repo.commit();
    repo.cjin(&["prove", "--full", "--because", "first"]).output().unwrap();
    raw(&repo, "crates/a/src/lib.rs", "pub fn one() -> i32 {\n    2 - 1\n}\n");
    checked(repo.cjin(&["prove", "--plan"]).output().unwrap(), 0);
    let proof = checked(repo.cjin(&["prove"]).output().unwrap(), 0);
    assert!(proof.contains("crates/a/tests/loose.rs declares no level. Add this line"), "{proof}");
    assert!(proof.lines().any(|l| l.starts_with("ran") && l.contains("loose_one")), "{proof}");
}

#[test]
fn item_2_a_cargo_compile_failure_is_recorded_for_plan_and_proven() {
    let repo = crate_a();
    repo.commit();
    repo.text(&["prove", "--full", "--because", "first"], 0);
    raw(&repo, "crates/a/src/lib.rs", "pub fn one() -> i32 {\n    \"one\"\n}\n");
    let proof = repo.cjin(&["prove"]).output().unwrap();
    assert_ne!(proof.status.code(), Some(0), "{proof:?}");
    let plan = checked(repo.cjin(&["prove", "--plan"]).output().unwrap(), 0);
    assert!(plan.contains("its tests cannot be known: the last listing of rs:crates/a failed"), "{plan}");
    let proven = checked(repo.cjin(&["proven"]).output().unwrap(), 1);
    assert!(proven.contains("the last listing of rs:crates/a failed"), "{proven}");
}

#[test]
fn item_2_a_cargo_compile_failure_met_by_init_is_recorded() {
    let repo = crate_a();
    repo.commit();
    raw(&repo, "crates/a/src/lib.rs", "pub fn one() -> i32 {\n    \"one\"\n}\n");
    repo.index();
    let init = repo.cjin(&["init"]).output().unwrap();
    let said = format!("{}{}", String::from_utf8_lossy(&init.stdout), String::from_utf8_lossy(&init.stderr));
    assert_eq!(init.status.code(), Some(1), "{said}");
    assert!(said.contains("the cargo runner's listing failed: rs:crates/a: ") && said.contains("could not compile `a`"), "{said}");
    let plan = checked(repo.cjin(&["prove", "--plan", "--base", "HEAD"]).output().unwrap(), 0);
    assert!(plan.contains("no current stored listing covers") && plan.contains("crates/a/tests/one.rs"), "{plan}\ninit said: {said}");
    assert!(!plan.contains("the last listing of rs:crates/a failed"), "{plan}\ninit said: {said}");
}

#[test]
fn item_2_init_names_every_failed_root_before_the_build_failure() {
    let repo = crate_a();
    raw(&repo, "jin.toml", "levels=['zut','zit','rit']\ncaller_env=['RUSTC_WRAPPER','CARGO_NET_OFFLINE','CARGO_TARGET_DIR','CARGO_PROFILE_TEST_DEBUG','CARGO_INCREMENTAL']\n[[runner]]\nname='rs'\nkind='cargo'\nroots=['crates/a']\n[[runner]]\nname='py'\nkind='pytest'\nprogram='cjin-intentionally-missing-python'\nroots=['tests']\n[feedback]\n[[zone]]\nname = \"a\"\npaths = [\"crates/a\"]\n");
    raw(&repo, "tests/test_a.py", "def test_a():\n    assert True\n");
    repo.commit();
    raw(&repo, "crates/a/src/lib.rs", "pub fn one() -> i32 {\n    \"one\"\n}\n");
    repo.index();
    let init = repo.cjin(&["init"]).output().unwrap();
    let said = format!("{}{}", String::from_utf8_lossy(&init.stdout), String::from_utf8_lossy(&init.stderr));
    assert_eq!(init.status.code(), Some(1), "{said}");
    let pytest = "the pytest runner's listing failed: py:tests: ";
    let cargo = "the cargo runner's listing failed: rs:crates/a: ";
    assert!(said.contains(pytest), "{said}");
    assert!(said.contains(cargo), "{said}");
    assert!(said.find(pytest).unwrap() < said.find(cargo).unwrap(), "{said}");
}

/// Item 4: a declaration moved to a level that has no receipt yet moves its test: the lower level's receipt drops it
/// and the higher level runs it and holds it; it is never in neither.
#[test]
fn item_4_a_declaration_moved_to_a_level_with_no_receipt_moves_its_test() {
    let repo = shop();
    raw(&repo, "tests/test_more.py", "# codechi:test zut\nfrom shop.cart import total\n\n\ndef test_empty():\n    assert total([]) == 0\n");
    repo.commit();
    let first = repo.text(&["prove", "--full", "--because", "first"], 0);
    assert!(first.contains("zone:shop zut holds; receipt") && first.contains("(2 tests)"), "{first}");
    let text = fs::read_to_string(repo.root.join("tests/test_more.py")).unwrap();
    raw(&repo, "tests/test_more.py", &text.replace("codechi:test zut", "codechi:test zit"));
    let moved = repo.text(&["prove", "--level", "zit"], 0);
    let line = |level: &str| moved.lines().find(|l| l.contains(&format!("zone:shop {level} holds"))).unwrap_or_default().to_string();
    assert!(line("zut").contains("(1 tests)"), "the zut receipt still holds the moved test: {moved}");
    assert!(line("zit").contains("(1 tests)"), "the moved test is in neither level: {moved}");
}

/// Item 4: the same when the move is committed before the proof, so the base revision no longer shows it.
#[test]
fn item_4_a_committed_declaration_move_to_a_level_with_no_receipt_moves_its_test() {
    let repo = shop();
    raw(&repo, "tests/test_more.py", "# codechi:test zut\nfrom shop.cart import total\n\n\ndef test_empty():\n    assert total([]) == 0\n");
    repo.commit();
    repo.text(&["prove", "--full", "--because", "first"], 0);
    let text = fs::read_to_string(repo.root.join("tests/test_more.py")).unwrap();
    raw(&repo, "tests/test_more.py", &text.replace("codechi:test zut", "codechi:test zit"));
    repo.commit();
    let moved = repo.text(&["prove", "--level", "zit", "--base", "HEAD"], 0);
    let line = |level: &str| moved.lines().find(|l| l.contains(&format!("zone:shop {level} holds"))).unwrap_or_default().to_string();
    assert!(line("zut").contains("(1 tests)"), "the zut receipt still holds the moved test: {moved}");
    assert!(line("zit").contains("(1 tests)"), "the moved test is in neither level: {moved}");
}

#[test]
fn tests_for_uses_the_latest_real_placement() {
    let repo = crate_a();
    raw(&repo, "crates/a/src/lib.rs", "pub fn one() -> i32 {\n    1\n}\n\n#[cfg(test)]\nmod one_tests;\n");
    raw(&repo, "crates/a/src/one_tests.rs", "// codechi:test zit\nuse super::*;\n\n#[test]\nfn one_is_still_one() {\n    assert_eq!(one(), 1);\n}\n");
    repo.commit();
    repo.text(&["prove", "--level", "zit", "--full", "--because", "first"], 0);
    let low = repo.text(&["tests-for", "crates/a/src/lib.rs", "--level", "zut"], 0);
    assert!(!low.contains("one_is_still_one"), "a zit test was given the lowest level: {low}");
    let json = repo.text(&["tests-for", "crates/a/src/lib.rs", "--level", "zit", "--json"], 0);
    let parsed: serde_json::Value = serde_json::from_str(json.trim()).unwrap();
    let test = parsed["tests"].as_array().unwrap().iter().find(|t| t["test"].as_str().unwrap_or("").ends_with("one_is_still_one"))
        .unwrap_or_else(|| panic!("{json}"));
    assert_eq!(test["level"], "zit", "{json}");
    assert_eq!(test["levels"], serde_json::json!(["zit"]), "{json}");
}

#[test]
fn tests_for_puts_an_undeclared_test_file_at_the_levels_its_place_allows() {
    let repo = crate_a();
    raw(&repo, "crates/a/src/lib.rs", "pub fn one() -> i32 {\n    1\n}\n\n#[cfg(test)]\nmod one_tests;\n");
    raw(&repo, "crates/a/src/one_tests.rs", "use super::*;\n\n#[test]\nfn one_is_still_one() {\n    assert_eq!(one(), 1);\n}\n");
    repo.commit();
    repo.text(&["prove", "--level", "zut", "--full", "--because", "first"], 0);
    for level in ["zut", "zit", "rit"] {
        let json = repo.text(&["tests-for", "crates/a/src/lib.rs", "--level", level, "--json"], 0);
        let parsed: serde_json::Value = serde_json::from_str(json.trim()).unwrap();
        let test = parsed["tests"].as_array().unwrap().iter().find(|t| t["test"].as_str().unwrap_or("").ends_with("one_is_still_one"))
            .unwrap_or_else(|| panic!("{level}: {json}"));
        assert_eq!(test["level"], "zut", "{level}: {json}");
        assert_eq!(test["levels"], serde_json::json!(["zut", "rit"]), "{level}: {json}");
    }
}

#[test]
fn tests_for_reads_declared_levels_from_the_file() {
    for (word, level, levels, warning) in [
        ("zut", "zut", serde_json::json!(["zut"]), None),
        ("unit", "zut", serde_json::json!(["zut", "rit"]), Some("crates/a/src/one_tests.rs declares level unit, which jin.toml does not list (levels: zut, zit, rit), so it is read as no declaration and runs at every level its place allows. Declare one of: zut, zit, rit.")),
    ] {
        let repo = crate_a();
        raw(&repo, "crates/a/src/lib.rs", "pub fn one() -> i32 {\n    1\n}\n\n#[cfg(test)]\nmod one_tests;\n");
        let test = "use super::*;\n\n#[test]\nfn one_is_still_one() {\n    assert_eq!(one(), 1);\n}\n";
        raw(&repo, "crates/a/src/one_tests.rs", &format!("// codechi:test zit\n{test}"));
        repo.commit();
        repo.text(&["prove", "--level", "zit", "--full", "--because", "first"], 0);
        raw(&repo, "crates/a/src/one_tests.rs", &format!("// codechi:test {word}\n{test}"));
        let out = repo.cjin_as_is(&["tests-for", "crates/a/src/lib.rs", "--level", "zut", "--json"]).output().unwrap();
        assert_eq!(out.status.code(), Some(0), "{word}: {out:?}");
        let json = String::from_utf8_lossy(&out.stdout);
        let parsed: serde_json::Value = serde_json::from_str(json.trim()).unwrap();
        let found = parsed["tests"].as_array().unwrap().iter().find(|t| t["test"].as_str().unwrap_or("").ends_with("one_is_still_one"))
            .unwrap_or_else(|| panic!("{word}: {json}"));
        assert_eq!(found["level"], level, "{word}: {json}");
        assert_eq!(found["levels"], levels, "{word}: {json}");
        if let Some(line) = warning {
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert_eq!(stderr.lines().filter(|actual| *actual == line).count(), 1, "{word}: {stderr}");
        }
    }
}

#[test]
fn tests_for_leaves_out_and_counts_tests_whose_file_is_not_stored() {
    let repo = crate_a();
    raw(&repo, "crates/a/src/lib.rs", "mod value;\npub use value::one;\n#[cfg(test)]\ninclude!(\"cases.inc\");\n");
    raw(&repo, "crates/a/src/value.rs", "pub fn one() -> i32 { 1 }\n");
    raw(&repo, "crates/a/src/cases.inc", "#[test]\nfn included_one() { assert_eq!(one(), 1); }\n");
    repo.commit();
    let proof = repo.text(&["prove", "--full", "--because", "first"], 0);
    assert!(proof.contains("included_one"), "{proof}");
    let output = repo.cjin(&["tests-for", "crates/a/src/lib.rs", "crates/a/src/value.rs"]).output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(!String::from_utf8_lossy(&output.stdout).contains("included_one"), "{output:?}");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "1 test left out: its file is not known until a prove stores it.\n");
}

#[test]
fn tests_for_puts_a_zit_file_outside_every_zone_at_rit_only() {
    let repo = shop();
    let config = fs::read_to_string(repo.root.join("jin.toml")).unwrap();
    raw(&repo, "jin.toml", &config.replace("roots=['tests']", "roots=['tests', 'outside']"));
    raw(&repo, "outside/test_empty.py", "# codechi:test zit\nfrom shop.cart import total\n\n\ndef test_empty():\n    assert total([]) == 0\n");
    repo.commit();
    repo.text(&["prove", "--level", "rit", "--full", "--because", "first"], 0);
    for (level, present) in [("zit", false), ("rit", true)] {
        let json = repo.text(&["tests-for", "shop/cart.py", "--level", level, "--json"], 0);
        let parsed: serde_json::Value = serde_json::from_str(json.trim()).unwrap();
        let test = parsed["tests"].as_array().unwrap().iter().find(|t| t["test"].as_str().unwrap().ends_with("::test_empty"));
        assert_eq!(test.is_some(), present, "{level}: {json}");
        if let Some(test) = test {
            assert_eq!(test["level"], "rit", "{level}: {json}");
            assert_eq!(test["levels"], serde_json::json!(["rit"]), "{level}: {json}");
        }
    }
}
