use super::package_roots;
use std::fs;

#[test]
fn package_roots_rows() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    fs::create_dir(top.join("pkg")).unwrap();
    fs::write(top.join("pkg/Cargo.toml"), "[package]\nname='p'\n").unwrap();
    assert_eq!(package_roots(top, &["pkg".into()]).unwrap(), ["pkg"]);
}
