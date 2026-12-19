// codechi:test zut
use cjin_runner_pytest::packages;

#[test]
fn a_package_under_target_is_found() {
    let files = ["fixtures/target/pkg/__init__.py".to_string()];
    assert_eq!(packages(&files), [("pkg".to_string(), "fixtures/target/pkg".to_string())]);
}

#[test]
fn packages_are_found_wherever_the_tests_are() {
    let files = [
        "src/shop/__init__.py", "src/shop/cart/__init__.py", "src/shop/cart/lines.py", "tools/lint/__init__.py",
        "tests/__init__.py", "tests/test_cart.py", "tests/unit/__init__.py", ".venv/lib/x/__init__.py", "pyproject.toml",
    ].map(String::from);
    assert_eq!(packages(&files), [("shop".to_string(), "src/shop".to_string()), ("lint".to_string(), "tools/lint".to_string())]);
}

#[test]
fn namespace_packages_are_found_beside_regular_ones() {
    let files = [
        "src/acme/billing/__init__.py", "src/acme/billing/core.py", "src/acme/shipping/rates.py", "src/shop/__init__.py",
        "plugins/loader.py", "tools/lint/__init__.py", "tests/test_billing.py", "setup.py", "docs/conf.py",
    ].map(String::from);
    assert_eq!(packages(&files), [
        ("plugins".to_string(), "plugins".to_string()), ("acme".to_string(), "src/acme".to_string()),
        ("shop".to_string(), "src/shop".to_string()), ("lint".to_string(), "tools/lint".to_string()),
    ]);
}

#[test]
fn a_namespace_package_whose_code_is_only_in_nested_folders_is_found() {
    let files = [
        "acme/billing/core.py", "acme/billing/rules/tax.py", "acme/shipping/__init__.py", "acme/shipping/rates.py",
        "tools/lint/__init__.py", "tests/test_core.py",
    ].map(String::from);
    assert_eq!(packages(&files), [("acme".to_string(), "acme".to_string()), ("lint".to_string(), "tools/lint".to_string())]);
}
