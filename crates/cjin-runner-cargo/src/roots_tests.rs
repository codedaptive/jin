use super::package_roots;
use std::fs;

#[test]
fn package_roots_rows() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    fs::create_dir(top.join("pkg")).unwrap();
    fs::write(top.join("pkg/Cargo.toml"), "[package]\nname='p'\n").unwrap();
    fs::create_dir(top.join("lib")).unwrap();
    assert_eq!(package_roots(top, &["pkg".into()]).unwrap(), ["pkg"]);
    let error = package_roots(top, &["lib".into()]).unwrap_err();
    assert!(error.starts_with("4:the cargo root \"lib\" holds no Cargo package"), "{error}");
    assert!(error.contains("\"pkg\""), "{error}");
}
