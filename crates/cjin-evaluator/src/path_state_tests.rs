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
    let executable = folder.path().join("executable");
    std::fs::write(&executable, "x").unwrap();
    std::fs::set_permissions(&executable, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::create_dir(folder.path().join("folder")).unwrap();
    let is_directory: fn(&str) -> bool = |state| state == "d";
    let is_unreadable: fn(&str) -> bool = |state| state.starts_with(cjin_rows::UNREADABLE);
    let is_hash: fn(&str) -> bool = |state| state == "h";
    let is_executable_hash: fn(&str) -> bool = |state| state == "c1b0730e0133447badcfd47fd144e254807b06e1+x";
    let stub_hash: fn(&[u8]) -> String = stub;
    for (name, hash, expected) in [
        ("socket", stub_hash, is_unreadable),
        ("file", stub, is_hash),
        ("executable", cjin_rows::blob_id, is_executable_hash),
        ("folder", stub, is_directory),
    ] {
        let path = folder.path().join(name);
        let state = file_state(&path, hash);
        assert!(expected(&state), "{name}: {state}");
    }
}
