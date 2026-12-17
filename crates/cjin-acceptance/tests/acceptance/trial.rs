// codechi:test rit
//! Trial 1 (TRIAL-1.md): each refusal or wrong behaviour the tester met by following Jin's own printed steps, done
//! again on a small repository of the same kind, with what rulings 61 to 68 say must happen instead.

use super::fixture::{checked, Repo};
use std::fs;

/// Writes `text` to `file` as it is, with no declaration line added.
fn raw(repo: &Repo, file: &str, text: &str) {
    let path = repo.root.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// The standard output of `cjin init --undeclared`, which exits 0.
fn undeclared(repo: &Repo) -> String {
    let out = repo.cjin(&["init", "--undeclared"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// `jin.toml` with `tables` added at its end.
fn add_to_config(repo: &Repo, tables: &str) {
    let path = repo.root.join("jin.toml");
    let text = fs::read_to_string(&path).unwrap();
    fs::write(path, format!("{text}\n{tables}")).unwrap();
}

/// Prepends each `<path>\t<line>` of `lines` to its file, after a shebang, as the tester's apply.py did.
fn apply(repo: &Repo, lines: &str) {
    for row in lines.lines() {
        let (file, line) = row.split_once('\t').unwrap_or_else(|| panic!("not <path>\\t<line>: {row}"));
        let path = repo.root.join(file);
        let text = fs::read_to_string(&path).unwrap();
        fs::write(path, format!("{line}\n{text}")).unwrap();
    }
}

/// Item 1 (ruling 64), Rust: `init --undeclared` lists the files the runner lists tests in (an integration test and a
/// unit-test file of its own) and never a fixture (`.json`, `.nix`) or a helper module with no test; applied as given,
/// nothing is refused. A helper declared by hand and then edited is refused with the fix that removes its line.
#[test]
fn item_1_undeclared_lists_only_test_files_and_a_declared_helper_is_told_to_drop_its_line() {
    let repo = Repo::cargo(&["crates/a"], "");
    raw(&repo, "crates/a/src/lib.rs", "pub fn one() -> i32 {\n    1\n}\n\n#[cfg(test)]\nmod one_tests;\n");
    raw(&repo, "crates/a/src/one_tests.rs", "use super::*;\n\n#[test]\nfn one_is_one() {\n    assert_eq!(one(), 1);\n}\n");
    raw(&repo, "crates/a/tests/t.rs", "mod common;\n\n#[test]\nfn helper_agrees() {\n    assert_eq!(common::helper(), a::one());\n}\n");
    raw(&repo, "crates/a/tests/common/mod.rs", "pub fn helper() -> i32 {\n    1\n}\n");
    raw(&repo, "crates/a/tests/fixtures/data.json", "{\"one\": 1}\n");
    raw(&repo, "crates/a/tests/fixtures/shell.nix", "{ }\n");
    repo.commit();
    repo.index();
    repo.text(&["init"], 0);
    repo.commit();
    let lines = undeclared(&repo);
    let files: Vec<&str> = lines.lines().filter_map(|l| l.split_once('\t')).map(|(file, _)| file).collect();
    assert_eq!(files, ["crates/a/src/one_tests.rs", "crates/a/tests/t.rs"], "init --undeclared listed: {lines}");
    for line in lines.lines() {
        assert!(line.ends_with("// codechi:test zut") || line.ends_with("// codechi:test zit"), "{line}");
    }
    apply(&repo, &lines);
    repo.commit();
    let proved = repo.json(&["prove", "--level", "zit", "--full", "--because", "the trial"], 0);
    assert_eq!(proved["ran"], 2, "{proved}");
    raw(&repo, "crates/a/tests/common/mod.rs", "// codechi:test zut\npub fn helper() -> i32 {\n    2 - 1\n}\n");
    repo.index();
    let refused = checked(repo.cjin(&["prove", "--level", "zut"]).output().unwrap(), 3);
    assert!(refused.contains("crates/a/tests/common/mod.rs declares level zut, but the runner lists no test in it"), "{refused}");
    assert!(refused.contains("remove the declaration line (codechi:test zut) if this file is a helper"), "{refused}");
}

/// Item 1 (ruling 64), Python: a `conftest.py`, a fake and an `__init__.py` are never listed; the test file is.
#[test]
fn item_1_undeclared_never_lists_a_conftest_a_fake_or_an_init_file() {
    let repo = Repo::new("[[runner]]\nname='py'\nkind='pytest'\nprogram='/opt/homebrew/bin/python3'\nroots=['tests']\n");
    repo.write("pytest.ini", "[pytest]\naddopts = --disable-plugin-autoload --assert=plain\n");
    raw(&repo, "shop/__init__.py", "");
    raw(&repo, "shop/cart.py", "def total(prices):\n    return sum(prices)\n");
    raw(&repo, "tests/__init__.py", "");
    raw(&repo, "tests/conftest.py", "import pytest\n\n\n@pytest.fixture\ndef prices():\n    return [1, 2]\n");
    raw(&repo, "tests/fakes.py", "class FakeCart:\n    def total(self):\n        return 0\n");
    raw(&repo, "tests/test_cart.py", "from shop.cart import total\n\n\ndef test_total(prices):\n    assert total(prices) == 3\n");
    repo.commit();
    repo.index();
    repo.text(&["init"], 0);
    let lines = undeclared(&repo);
    let files: Vec<&str> = lines.lines().filter_map(|l| l.split_once('\t')).map(|(file, _)| file).collect();
    assert_eq!(files, ["tests/test_cart.py"], "init --undeclared listed: {lines}");
}

/// Ruling 64 (and the review's item 8): when a runner's listing fails, `init` refuses and says which listing; it never
/// falls back to guessing test files from their names.
#[test]
fn item_1_an_incomplete_listing_is_refused_not_guessed() {
    let repo = Repo::cargo(&["crates/a"], "");
    raw(&repo, "crates/a/src/lib.rs", "pub fn one() -> i32 {\n    1\n}\n");
    raw(&repo, "crates/a/tests/broken.rs", "#[test]\nfn does_not_build() {\n    let x: i32 = \"text\";\n}\n");
    raw(&repo, "crates/a/tests/helper_tests.rs", "pub fn nothing() {}\n");
    repo.commit();
    repo.index();
    for args in [&["init"][..], &["init", "--undeclared"]] {
        let out = repo.cjin(args).output().unwrap();
        let said = checked(out, 3);
        assert!(said.contains("listing failed") && said.contains("never guesses them from file names"), "{args:?}: {said}");
    }
}

/// Item 2 (ruling 61): a first `prove --within 150s` on a repository with no stored durations runs its tests: a file of
/// six tests is launched though six times the 30 s limit is more than the bound.
#[test]
fn item_2_a_first_bounded_proof_runs_tests() {
    let repo = Repo::cargo(&["suite"], "");
    add_to_config(&repo, "[[zone]]\nname='suite'\npaths=['suite']\n");
    repo.write("suite/src/lib.rs", "pub fn one() -> i32 {\n    1\n}\n");
    let tests: String = (0..6).map(|n| format!("#[test]\nfn t{n}() {{\n    assert_eq!(suite::one(), 1);\n}}\n")).collect();
    repo.write("suite/tests/many.rs", &tests);
    repo.commit();
    repo.write("suite/src/lib.rs", "pub fn one() -> i32 {\n    2 - 1\n}\n");
    let first = repo.json(&["prove", "--level", "zut", "--within", "150s"], 0);
    assert_eq!(first["ran"], 6, "{first}");
}

/// Item 4 (ruling 67): a root `init` accepts is one `prove` accepts: `roots = ["crates"]`, a folder of packages.
#[test]
fn item_4_a_folder_of_packages_is_a_root_init_and_prove_both_accept() {
    let repo = Repo::new("caller_env=['RUSTC_WRAPPER','CARGO_NET_OFFLINE','CARGO_TARGET_DIR','CARGO_PROFILE_TEST_DEBUG','CARGO_INCREMENTAL']\n\
        [[runner]]\nname='rs'\nkind='cargo'\nroots=['crates']\n");
    repo.write("Cargo.toml", "[workspace]\nresolver='2'\nmembers=['crates/a']\n");
    repo.package("crates/a", "");
    repo.write("crates/a/src/lib.rs", "pub fn one() -> i32 {\n    1\n}\n");
    repo.write("crates/a/tests/t.rs", "#[test]\nfn one() {\n    assert_eq!(a::one(), 1);\n}\n");
    repo.commit();
    repo.index();
    let drafted = repo.text(&["init"], 0);
    assert!(drafted.contains("cjin init wrote 1 zones"), "{drafted}");
    repo.commit();
    let proved = repo.json(&["prove", "--level", "zut", "--full", "--because", "the trial"], 0);
    assert_eq!(proved["ran"], 1, "{proved}");
}

/// Item 5 (ruling 67): a Cargo build folder that holds the checkout is refused at once with the fix.
#[test]
fn item_5_a_build_folder_holding_the_checkout_is_refused_with_its_fix() {
    let repo = Repo::cargo(&["suite"], "");
    repo.write("suite/src/lib.rs", "pub fn one() -> i32 {\n    1\n}\n");
    repo.write("suite/tests/t.rs", "#[test]\nfn one() {\n    assert_eq!(suite::one(), 1);\n}\n");
    repo.commit();
    repo.index();
    let holding = repo.root.parent().unwrap().to_path_buf();
    let out = repo.cjin(&["prove", "--level", "zut", "--full", "--because", "the trial"]).env("CARGO_TARGET_DIR", &holding).output().unwrap();
    let said = checked(out, 3);
    assert!(said.contains("holds this checkout") && said.contains("Fix: point CARGO_TARGET_DIR"), "{said}");
}

/// Items 3 and 8 (rulings 62 and 68): packages a and b use each other only through their tests (a dev-dependency
/// cycle). `init` advises no merge and names the tests with their two fixes. A test of a, built from b's code, is not
/// reported as reading b; a plan ends without a count it does not know.
#[test]
fn items_3_and_8_tests_across_zones_are_named_not_merged_and_what_a_test_is_built_from_is_no_read() {
    let repo = Repo::cargo(&["crates/a", "crates/b"], "");
    repo.package("crates/a", "[dev-dependencies]\nb = { path = '../b' }");
    repo.package("crates/b", "[dev-dependencies]\na = { path = '../a' }");
    repo.write("crates/a/src/lib.rs", "pub fn one() -> i32 {\n    1\n}\n");
    repo.write("crates/b/src/lib.rs", "pub fn two() -> i32 {\n    2\n}\n");
    repo.write("crates/a/tests/t.rs", "#[test]\nfn uses_b() {\n    assert_eq!(a::one() * 2, b::two());\n}\n");
    repo.write("crates/b/tests/u.rs", "#[test]\nfn uses_a() {\n    assert_eq!(b::two(), a::one() + 1);\n}\n");
    repo.commit();
    repo.index();
    let advice = repo.text(&["init"], 0);
    assert!(!advice.contains("Merge these"), "a test-only cycle was advised as a merge: {advice}");
    assert!(advice.contains("Test files that use another zone's code"), "{advice}");
    assert!(advice.contains("test b's code through a stand-in in a") || advice.contains("test a's code through a stand-in in b"), "{advice}");
    repo.commit();
    repo.json(&["prove", "--level", "zut", "--full", "--because", "the trial"], 0);
    repo.write("crates/a/src/lib.rs", "pub fn one() -> i32 {\n    2 - 1\n}\n");
    let plan = repo.text(&["prove", "--level", "zut", "--plan"], 0);
    assert!(!plan.contains("0 tests"), "{plan}");
    assert!(plan.trim_end().ends_with("exit 0") && plan.contains("plan: nothing was listed, run or written"), "{plan}");
    let proved = repo.text(&["prove", "--level", "zut"], 0);
    assert!(!proved.contains("but reads"), "what a test is built from was reported as a read: {proved}");
}

/// Items 6 and 7 (rulings 63 and 65): with no `levels`, `init` writes the line; on an existing map, every rerun
/// changes nothing and prints the paths to add, one per line.
#[test]
fn items_6_and_7_init_writes_the_levels_and_never_changes_a_map_that_exists() {
    let repo = Repo::new("");
    let config = "[[runner]]\nname='py'\nkind='pytest'\nprogram='/opt/homebrew/bin/python3'\nroots=['tests']\n\n\
        [[zone]]\nname='shop'\npaths=['shop']\n";
    raw(&repo, "jin.toml", config);
    repo.write("pytest.ini", "[pytest]\naddopts = --disable-plugin-autoload --assert=plain\n");
    raw(&repo, "shop/__init__.py", "");
    raw(&repo, "shop/cart.py", "def total(prices):\n    return sum(prices)\n");
    raw(&repo, "tests/test_cart.py", "# codechi:test zut\nfrom shop.cart import total\n\n\ndef test_total():\n    assert total([1, 2]) == 3\n");
    repo.commit();
    repo.index();
    let refused = checked(repo.cjin(&["prove", "--level", "zut", "--plan"]).output().unwrap(), 3);
    assert!(refused.contains("lists no levels") && refused.contains("levels = [\"zut\", \"zit\", \"rit\"]"), "{refused}");
    let first = repo.text(&["init"], 0);
    let written = fs::read_to_string(repo.root.join("jin.toml")).unwrap();
    assert_eq!(written, format!("levels = [\"zut\", \"zit\", \"rit\"]\n{config}"), "{first}");
    for _ in 0..2 {
        let again = repo.text(&["init"], 0);
        assert_eq!(fs::read_to_string(repo.root.join("jin.toml")).unwrap(), written, "a rerun changed jin.toml: {again}");
        assert!(again.contains("\n    shop\ttests\n"), "ruling 90, the folder: {again}");
    }
}

/// Item 8 (ruling 67): each verb answers `--help`, and `cjin --help` names `--within` and `--jobs`.
#[test]
fn item_8_every_verb_answers_help() {
    let repo = Repo::new("");
    let all = repo.text(&["--help"], 0);
    assert!(all.contains("--within <time>") && all.contains("--jobs <n>"), "{all}");
    for verb in ["prove", "proven", "tests-for", "forget", "new-test", "init", "show"] {
        repo.text(&[verb, "--help"], 0);
    }
}
