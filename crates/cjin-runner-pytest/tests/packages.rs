// codechi:test zut
//! The Python packages of a repository, from its file list.
use cjin_runner_pytest::packages;

#[test]
fn packages_are_found_wherever_the_tests_are() {
    let files = [
        "src/shop/__init__.py", "src/shop/cart/__init__.py", "src/shop/cart/lines.py", "tools/lint/__init__.py",
        "tests/__init__.py", "tests/test_cart.py", "tests/unit/__init__.py", ".venv/lib/x/__init__.py", "pyproject.toml",
    ].map(String::from);
    assert_eq!(packages(&files), [("shop".to_string(), "src/shop".to_string()), ("lint".to_string(), "tools/lint".to_string())]);
}
