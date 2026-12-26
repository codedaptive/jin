// codechi:test zut
use super::manifest_probe;
use std::{
    ffi::CString,
    fs,
    os::unix::{ffi::OsStrExt, fs::PermissionsExt},
};

#[test]
fn manifest_probe_separates_runner_tables_from_unclaimed_notes() {
    let dir = std::env::temp_dir().join(format!("manifest-probe-{}", std::process::id()));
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
        ("fifo", vec![], "# Cargo.toml is unreadable: Jin may not read it.\n"),
        ("unreadable", vec!["# Cargo.toml is unreadable: Jin may not read it.\n[[runner]]\nname = \"rs\"\nkind = \"cargo\"\nroots = [\".\"]"], ""),
        ("cargo", vec!["[[runner]]\nname = \"rs\"\nkind = \"cargo\"\nroots = [\".\"]"], ""),
        ("python", vec!["[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"tests\"]"], ""),
    ].map(|(name, tables, notes)| (name, manifest_probe(&dir.join(name)), tables, notes));
    fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o600)).unwrap();
    fs::remove_dir_all(dir).unwrap();
    assert_eq!(made, 0);
    for (name, (tables, unclaimed), expected_tables, expected_notes) in rows {
        assert_eq!(tables, expected_tables, "{name}");
        assert_eq!(unclaimed, expected_notes, "{name}");
    }
}
