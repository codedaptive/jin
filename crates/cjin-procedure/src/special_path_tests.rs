// codechi:test zut
use crate::special_path::special_path;
use std::fs;
use std::os::unix::{fs::symlink, net::UnixListener};

#[test]
fn special_paths() {
    let dir = std::env::temp_dir().join(format!("special_paths-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let listener = UnixListener::bind(dir.join("s")).unwrap();
    fs::write(dir.join("file"), b"").unwrap();
    symlink("s", dir.join("link")).unwrap();
    let rows = [("s", true), ("file", false), ("missing", false), ("link", true)]
        .map(|(name, expected)| (name, special_path(&dir.join(name)), expected));
    drop(listener);
    fs::remove_dir_all(dir).unwrap();
    for (name, actual, expected) in rows {
        assert_eq!(actual, expected, "{name}");
    }
}
