// codechi:test rit
//! The k12 review's procedure items that need git's own bytes and a real listing, through the `cjin` command.

use super::fixture::{checked, Repo};
use std::fs;

/// Writes `text` to `file` as it is, with no declaration line added.
fn raw(repo: &Repo, file: &str, text: &str) {
    let path = repo.root.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A pytest repository whose zone `shop` holds its code (`shop/cart.py`) and its tests (`tests/`).
fn shop(program: &str) -> Repo {
    let repo = Repo::new(&format!(
        "[[runner]]\nname='py'\nkind='pytest'\nprogram='{program}'\nroots=['tests']\n\n[[zone]]\nname='shop'\npaths=['shop', 'tests']\n"
    ));
    repo.write("pytest.ini", "[pytest]\naddopts = --disable-plugin-autoload --assert=plain\n");
    raw(&repo, "shop/__init__.py", "");
    raw(&repo, "shop/cart.py", "def total(prices):\n    return sum(prices)\n");
    repo
}

/// k12 review, list two (declaration_only.rs): only a verified declaration is exempt. A line that reads like one,
/// added inside a multiline string of a declared test file, changes the test: the plan picks it.
#[test]
fn a_declaration_like_line_inside_a_multiline_string_is_a_change() {
    let repo = shop("/opt/homebrew/bin/python3");
    let test = "# codechi:test zut\nfrom shop.cart import total\n\nEXPECTED = \"\"\"\nthree\n\"\"\"\n\n\ndef test_total():\n    assert EXPECTED.count(\"\\n\") == 2\n    assert total([1, 2]) == 3\n";
    raw(&repo, "tests/test_cart.py", test);
    repo.commit();
    raw(&repo, "tests/test_cart.py", &test.replace("three\n", "three\n# codechi:test zut\n"));
    let plan = checked(repo.cjin(&["prove", "--level", "zut", "--plan", "--base", "HEAD"]).output().unwrap(), 0);
    assert!(plan.contains("the tests in tests/test_cart.py"), "an edit inside a string was taken for a declaration: {plan}");
}

/// k12 review, list one (scope.rs, write.rs): a declaration that names another level moves its tests between
/// receipts: the lower level's receipt drops them and the higher one holds them.
#[test]
fn a_declaration_moved_to_another_level_moves_its_tests_between_receipts() {
    let repo = shop("/opt/homebrew/bin/python3");
    raw(&repo, "tests/test_cart.py", "# codechi:test zut\nfrom shop.cart import total\n\n\ndef test_total():\n    assert total([1, 2]) == 3\n");
    raw(&repo, "tests/test_more.py", "# codechi:test zut\nfrom shop.cart import total\n\n\ndef test_empty():\n    assert total([]) == 0\n");
    repo.commit();
    let first = checked(repo.cjin(&["prove", "--level", "zit", "--full", "--because", "first"]).output().unwrap(), 0);
    assert!(first.contains("zone:shop zut holds; receipt") && first.contains("(2 tests)"), "{first}");
    let text = fs::read_to_string(repo.root.join("tests/test_more.py")).unwrap();
    raw(&repo, "tests/test_more.py", &text.replace("codechi:test zut", "codechi:test zit"));
    let moved = checked(repo.cjin(&["prove", "--level", "zit"]).output().unwrap(), 0);
    let line = |level: &str| moved.lines().find(|l| l.contains(&format!("zone:shop {level} holds"))).unwrap_or_default().to_string();
    assert!(line("zut").contains("(1 tests)"), "the zut receipt still holds the moved test: {moved}");
    assert!(line("zit").contains("(1 tests)"), "the zit receipt does not hold the moved test: {moved}");
}

#[test]
fn a_plan_right_after_init_failed_to_list_refuses() {
    let repo = shop("/nonexistent/python3");
    raw(&repo, "tests/test_cart.py", "# codechi:test zut\nfrom shop.cart import total\n\n\ndef test_total():\n    assert total([1, 2]) == 3\n");
    repo.commit();
    repo.index();
    let init = repo.cjin(&["init"]).output().unwrap();
    let said = format!("{}{}", String::from_utf8_lossy(&init.stdout), String::from_utf8_lossy(&init.stderr));
    assert!(said.contains("listing failed"), "{said}");
    let plan = checked(repo.cjin(&["prove", "--level", "zut", "--plan", "--base", "HEAD"]).output().unwrap(), 3);
    assert!(plan.contains("its tests cannot be known: the last listing of py:"), "{plan}");
    raw(&repo, "shop/cart.py", "def total(prices):\n    return sum(prices, 0)\n");
    let stale = repo.cjin(&["prove", "--level", "zut", "--plan", "--base", "HEAD"]).output().unwrap();
    let stale = format!("{}{}", String::from_utf8_lossy(&stale.stdout), String::from_utf8_lossy(&stale.stderr));
    assert!(!stale.contains("the last listing of py:"), "a kept failure answered after a file changed: {stale}");
}
