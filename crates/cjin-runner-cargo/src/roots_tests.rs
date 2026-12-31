use super::package_roots;
use std::fs;

#[test]
fn package_roots_rows() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    fs::create_dir_all(top.join("pkg/src")).unwrap();
    fs::write(top.join("pkg/src/lib.rs"), "").unwrap();
    fs::write(top.join("pkg/Cargo.toml"), "[package]\nname='p'\nversion='0.1.0'\nedition='2021'\n").unwrap();
    fs::create_dir(top.join("lib")).unwrap();
    assert_eq!(package_roots(top, &["pkg".into()], None).unwrap(), ["pkg"]);
    let error = package_roots(top, &["lib".into()], None).unwrap_err();
    assert!(error.starts_with("4:the cargo root \"lib\" holds no Cargo package"), "{error}");
    assert!(error.contains("\"pkg\""), "{error}");
}
