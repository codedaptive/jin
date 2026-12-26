// codechi:test zut
use super::template_for;
use std::{ffi::CString, fs, os::unix::ffi::OsStrExt};

#[test]
fn template_for_offers_the_found_runners_or_one_of_each_kind() {
    let dir = std::env::temp_dir().join(format!("template-for-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::create_dir(dir.join("empty")).unwrap();
    fs::create_dir(dir.join("cargo")).unwrap();
    fs::write(dir.join("cargo/Cargo.toml"), "").unwrap();
    fs::create_dir(dir.join("fifo")).unwrap();
    let fifo = CString::new(dir.join("fifo/Cargo.toml").as_os_str().as_bytes()).unwrap();
    // SAFETY: `fifo` is a NUL-terminated string that outlives the call.
    let made = unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) };
    let rows = [
        ("empty", "levels = [\"zut\", \"zit\", \"rit\"]\n\n# Keep the runners this repository uses; a root is a folder the runner lists tests in.\n[[runner]]\nname = \"rs\"\nkind = \"cargo\"\nroots = [\".\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\".\"]\n\n[[runner]]\nname = \"swift\"\nkind = \"swift\"\nroots = [\".\"]"),
        ("cargo", "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"rs\"\nkind = \"cargo\"\nroots = [\".\"]"),
        ("fifo", "levels = [\"zut\", \"zit\", \"rit\"]\n\n# Cargo.toml is unreadable: Jin may not read it.\n# Keep the runners this repository uses; a root is a folder the runner lists tests in.\n[[runner]]\nname = \"rs\"\nkind = \"cargo\"\nroots = [\".\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\".\"]\n\n[[runner]]\nname = \"swift\"\nkind = \"swift\"\nroots = [\".\"]"),
    ].map(|(name, expected)| (name, template_for(&dir.join(name)), expected));
    fs::remove_dir_all(dir).unwrap();
    assert_eq!(made, 0);
    for (name, actual, expected) in rows {
        assert_eq!(actual, expected, "{name}");
    }
}
