// codechi:test rit
//! The k14 review's items (REVIEW-k14.md, list one) on small repositories; each fails on the k14 code.

use super::fixture::{checked, Repo};
use std::fs;

/// Writes `text` to `file` as it is, with no declaration line added.
fn raw(repo: &Repo, file: &str, text: &str) {
    let path = repo.root.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A pytest repository: `shop/cart.py` and its zut test `tests/test_cart.py`, in zone `shop`.
fn shop() -> Repo {
    let repo = Repo::new(
        "[[runner]]\nname='py'\nkind='pytest'\nprogram='/opt/homebrew/bin/python3'\nroots=['tests']\n\n[[zone]]\nname='shop'\npaths=['shop', 'tests']\n",
    );
    repo.write("pytest.ini", "[pytest]\naddopts = --disable-plugin-autoload --assert=plain\n");
    raw(&repo, "shop/__init__.py", "");
    raw(&repo, "shop/cart.py", "def total(prices):\n    return sum(prices)\n");
    raw(&repo, "tests/test_cart.py", "# codechi:test zut\nfrom shop.cart import total\n\n\ndef test_total():\n    assert total([1, 2]) == 3\n");
    repo
}

const MORE: &str = "from shop.cart import total\n\n\ndef test_empty():\n    assert total([]) == 0\n";

/// Item 1: a test file added after the runner's listing was stored, declaring no level, is not yet known to a plan,
/// never taken for a file holding no test; and a file a proof refuses is never counted in the plan's size. On k14 the
/// stale listing made the new file testless, and the plan said nothing of it.
#[test]
fn item_1_a_plan_never_takes_a_file_added_after_the_stored_listing_for_one_holding_no_test() {
    let repo = shop();
    repo.commit();
    raw(&repo, "shop/cart.py", "def total(prices):\n    return sum(list(prices))\n");
    checked(repo.cjin(&["prove", "--level", "zut", "--base", "HEAD"]).output().unwrap(), 0);
    repo.commit();
    raw(&repo, "tests/test_more.py", MORE);
    raw(&repo, "shop/cart.py", "def total(prices):\n    return sum(tuple(prices))\n");
    repo.git(&["add", "-A"]);
    let plan = checked(repo.cjin(&["prove", "--level", "zut", "--base", "HEAD", "--plan"]).output().unwrap(), 0);
    assert!(plan.lines().any(|l| l.contains("not yet known") && l.contains("tests/test_more.py")), "{plan}");
    let proof = checked(repo.cjin(&["prove", "--level", "zut", "--base", "HEAD"]).output().unwrap(), 3);
    assert!(proof.contains("tests/test_more.py declares no level"), "{proof}");
    let plan = checked(repo.cjin(&["prove", "--level", "zut", "--base", "HEAD", "--plan"]).output().unwrap(), 3);
    let size = plan.lines().find(|l| l.starts_with("size")).unwrap_or_default();
    assert!(size.contains("the listings name 1 test more"), "a refused file's test was counted: {plan}");
}

/// Item 3: a test file whose declaration alone moves from a zone level to a repository level is proved at the level it
/// moved to. On k14 the move was dropped while choosing the nodes in scope, and the test ran nowhere.
#[test]
fn item_3_a_declaration_moved_to_a_repository_level_is_proved_there() {
    let repo = shop();
    raw(&repo, "tests/test_more.py", &format!("# codechi:test zut\n{MORE}"));
    repo.commit();
    repo.text(&["prove", "--full", "--because", "first"], 0);
    raw(&repo, "tests/test_more.py", &format!("# codechi:test rit\n{MORE}"));
    let moved = repo.text(&["prove", "--level", "rit", "--base", "HEAD"], 0);
    assert!(moved.lines().any(|l| l.starts_with("ran pass") && l.contains("test_more.py")), "the moved test ran nowhere: {moved}");
}

/// Item 3: with no receipt at a level, a test file of that level that only changed since a receipt at another level,
/// its declaration the same, is not taken for a move. On k14 every difference from the other level's receipt was.
#[test]
fn item_3_a_file_that_only_changed_since_another_levels_receipt_is_not_a_move() {
    let repo = shop();
    raw(&repo, "tests/test_wide.py", &format!("# codechi:test zit\n{MORE}"));
    repo.commit();
    repo.text(&["prove", "--full", "--because", "first"], 0);
    raw(&repo, "tests/test_wide.py", &format!("# codechi:test zit\n{MORE}\n\ndef test_one():\n    assert total([1]) == 1\n"));
    repo.commit();
    let text = repo.text(&["prove", "--level", "zit", "--base", "HEAD", "--plan"], 0);
    assert!(!text.contains("test_wide.py"), "a file that changed but did not move was picked at zit: {text}");
}
