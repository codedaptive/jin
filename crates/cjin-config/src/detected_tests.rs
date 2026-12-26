// codechi:test zut
use super::detected_runners;
use std::{
    ffi::CString,
    fs,
    os::unix::{ffi::OsStrExt, fs::PermissionsExt},
};

#[test]
fn detected_runners_offers_present_manifests_and_names_unreadable_ones() {
    let dir = std::env::temp_dir().join(format!("detected-runners-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    for name in ["fifo", "cargo", "python", "unreadable"] {
        fs::create_dir(dir.join(name)).unwrap();
    }
    let fifo = CString::new(dir.join("fifo/Cargo.toml").as_os_str().as_bytes()).unwrap();
    // SAFETY: `fifo` is a NUL-terminated string that outlives the call.
    let made = unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) };
    fs::write(dir.join("cargo/Cargo.toml"), "").unwrap();
    fs::write(dir.join("python/pyproject.toml"), "").unwrap();
    fs::create_dir(dir.join("python/tests")).unwrap();
    let unreadable = dir.join("unreadable/Cargo.toml");
    fs::write(&unreadable, "").unwrap();
    fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o000)).unwrap();
    let rows = [
        ("fifo", vec![]),
        ("unreadable", vec!["# Cargo.toml is unreadable: Jin may not read it.\n[[runner]]\nname = \"rs\"\nkind = \"cargo\"\nroots = [\".\"]".to_string()]),
        ("cargo", vec!["[[runner]]\nname = \"rs\"\nkind = \"cargo\"\nroots = [\".\"]".to_string()]),
        ("python", vec!["[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"tests\"]".to_string()]),
    ].map(|(name, expected)| (name, detected_runners(&dir.join(name)), expected));
    fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o600)).unwrap();
    fs::remove_dir_all(dir).unwrap();
    assert_eq!(made, 0);
    for (name, actual, expected) in rows {
        assert_eq!(actual, expected, "{name}");
    }
}
