// codechi:test zut
use super::path_state;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixListener;

#[test]
fn path_state_is_unreadable_for_a_socket_the_hash_for_a_regular_file_and_d_for_a_folder() {
    let folder = tempfile::tempdir().unwrap();
    let _listener = UnixListener::bind(folder.path().join("socket")).unwrap();
    let file = folder.path().join("file");
    std::fs::write(&file, "x").unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
    let executable = folder.path().join("executable");
    std::fs::write(&executable, "x").unwrap();
    std::fs::set_permissions(&executable, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::create_dir(folder.path().join("folder")).unwrap();
    let is_unreadable: fn(&str) -> bool = |state| state.starts_with(cjin_rows::UNREADABLE);
    let is_hash: fn(&str) -> bool = |state| state == "c1b0730e0133447badcfd47fd144e254807b06e1";
    let is_executable_hash: fn(&str) -> bool = |state| state == "c1b0730e0133447badcfd47fd144e254807b06e1+x";
    let is_directory: fn(&str) -> bool = |state| state == "d";
    for (name, expected) in [
        ("socket", is_unreadable),
        ("file", is_hash),
        ("executable", is_executable_hash),
        ("folder", is_directory),
    ] {
        let state = path_state(&folder.path().join(name));
        assert!(expected(&state), "{name}: {state}");
    }
}
