use crate::builds_product::builds_product;
use cjin_cases::{TestCase, TestKind};

#[test]
fn builds_product_holds_for_tests_cargo_builds_into_the_product() {
    let cargo = |kind: &str| TestKind::Cargo { root: "a".into(), kind: kind.into(), target: "a".into(), name: "t".into() };
    for (label, kind, expected) in [
        ("cargo unit", cargo("unit"), true),
        ("cargo bin", cargo("bin"), true),
        ("cargo test", cargo("test"), false),
        ("cargo doc", cargo("doc"), false),
        ("pytest", TestKind::Pytest { node: "a/test_x.py::t".into() }, false),
    ] {
        let case = TestCase { id: "r:x".into(), runner: "r".into(), kind };
        assert_eq!(builds_product(&case), expected, "{label}");
    }
}
