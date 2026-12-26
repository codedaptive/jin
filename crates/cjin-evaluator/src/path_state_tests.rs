// codechi:test zut
use super::file_state;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixListener;

fn stub(_: &[u8]) -> String {
    "h".into()
}

#[test]
fn file_state_is_unreadable_for_a_socket_and_the_hash_for_a_regular_file() {
    let folder = tempfile::tempdir().unwrap();
    let _listener = UnixListener::bind(folder.path().join("socket")).unwrap();
    let file = folder.path().join("file");
    std::fs::write(&file, "x").unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
    let is_unreadable: fn(&str) -> bool = |state| state.starts_with(cjin_rows::UNREADABLE);
    let is_hash: fn(&str) -> bool = |state| state == "h";
    for (name, expected) in [("socket", is_unreadable), ("file", is_hash)] {
        let path = folder.path().join(name);
        let state = file_state(&path, &std::fs::metadata(&path).unwrap(), stub);
        assert!(expected(&state), "{name}: {state}");
    }
}
