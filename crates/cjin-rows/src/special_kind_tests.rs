// codechi:test zut
use crate::special_kind;
use std::os::unix::{fs::symlink, net::UnixListener};

#[test]
fn special_kind_is_true_for_a_socket_and_a_link_to_it_only() {
    let folder = std::env::temp_dir().join(format!("special_kind-{}", std::process::id()));
    std::fs::create_dir(&folder).unwrap();
    let _listener = UnixListener::bind(folder.join("socket")).unwrap();
    std::fs::write(folder.join("file"), "x").unwrap();
    std::fs::create_dir(folder.join("folder")).unwrap();
    symlink(folder.join("socket"), folder.join("link")).unwrap();
    let rows = [("socket", true), ("file", false), ("folder", false), ("link", true)];
    let found = rows.map(|(name, _)| (name, special_kind(&std::fs::metadata(folder.join(name)).unwrap())));
    std::fs::remove_dir_all(&folder).unwrap();
    for (row, expected) in found.into_iter().zip(rows) {
        assert_eq!(row, expected);
    }
}
