// codechi:test zut
use super::pinned_dirs;

#[cfg(unix)]
#[test]
fn pinned_dirs_are_canonical_under_linked_homes() {
    let root = tempfile::tempdir().unwrap();
    let real = root.path().join("real");
    let link = root.path().join("link");
    std::fs::create_dir(&real).unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let cargo = link.join("cargo").to_string_lossy().into_owned();
    let rustup = link.join("rustup").to_string_lossy().into_owned();
    let dirs = pinned_dirs(false, |key| match key {
        "CARGO_HOME" => Some(cargo.clone()),
        "RUSTUP_HOME" => Some(rustup.clone()),
        _ => None,
    });
    let real = crate::cargo_path(&real, plain_path::canonical).unwrap();
    let expected = [real.join("cargo/registry"), real.join("cargo/git"), real.join("rustup")];
    assert_eq!(dirs.unwrap(), expected);
}
