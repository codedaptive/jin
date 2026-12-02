use std::env;
use std::fs;

use super::{real_tool, write_file, World};

/// Writes `w.root/rel` with `text` and the given mode.
#[cfg(unix)]
fn program(w: &World, rel: &str, text: &str, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    write_file(&w.root, rel, text);
    fs::set_permissions(w.root.join(rel), fs::Permissions::from_mode(mode)).unwrap();
}

/// (name, the PATH folders in order, the program expected: a file under the world, or None)
type Row = (&'static str, &'static [&'static str], Option<&'static str>);

fn check_rows(w: &World, rows: &[Row]) {
    for (name, folders, want) in rows {
        let path = env::join_paths(folders.iter().map(|f| w.root.join(f))).unwrap();
        let got = real_tool(name, &path).map(|p| spelled(&p));
        assert_eq!(got, want.map(|rel| spelled(&w.root.join(rel))), "{name} on {folders:?}");
    }
}

/// The path as compared: as it is on unix.
#[cfg(unix)]
fn spelled(path: &std::path::Path) -> Vec<String> {
    path.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect()
}

/// The path as compared on Windows: each part lower-cased, as Windows names a file ignoring case and real_tool spells
/// the extension as PATHEXT does (`.EXE` in the default list).
#[cfg(windows)]
fn spelled(path: &std::path::Path) -> Vec<String> {
    path.components().map(|c| c.as_os_str().to_string_lossy().to_lowercase()).collect()
}

#[cfg(unix)]
#[test]
fn finds_the_first_real_program_past_slot_shims() {
    let w = World::new();
    program(&w, "shims/cargo", "#!/bin/sh\nexec \"$(dirname \"$0\")/codeteam-slot\" cargo \"$@\"\n", 0o755);
    program(&w, "real/cargo", "#!/bin/sh\necho real cargo\n", 0o755);
    program(&w, "later/cargo", "#!/bin/sh\necho later cargo\n", 0o755);
    program(&w, "plain/pytest", "#!/bin/sh\necho not executable\n", 0o644);
    program(&w, "real/pytest", "#!/bin/sh\necho real pytest\n", 0o755);
    fs::create_dir_all(w.root.join("dir/go")).unwrap();

    check_rows(&w, &[
        ("cargo", &["shims", "real", "later"], Some("real/cargo")),
        ("cargo", &["later", "real"], Some("later/cargo")),
        ("cargo", &["shims"], None),
        ("pytest", &["plain", "real"], Some("real/pytest")),
        ("go", &["dir", "real"], None),
        ("swift", &["shims", "real"], None),
    ]);
}

/// Windows' form: a program is a file with a PATHEXT extension, tried in PATHEXT's order (Windows' default puts
/// .EXE before .CMD); a file with no extension is not one.
#[cfg(windows)]
#[test]
fn finds_the_first_real_program_past_slot_shims() {
    let w = World::new();
    write_file(&w.root, "shims/cargo.cmd", "@\"%~dp0codeteam-slot\" cargo %*\r\n");
    write_file(&w.root, "real/cargo.exe", "real cargo");
    write_file(&w.root, "later/cargo.exe", "later cargo");
    write_file(&w.root, "plain/pytest", "no extension");
    write_file(&w.root, "real/pytest.cmd", "@echo real pytest\r\n");
    write_file(&w.root, "real/pytest.exe", "real pytest");
    fs::create_dir_all(w.root.join("dir/go.exe")).unwrap();

    check_rows(&w, &[
        ("cargo", &["shims", "real", "later"], Some("real/cargo.exe")),
        ("cargo", &["later", "real"], Some("later/cargo.exe")),
        ("cargo", &["shims"], None),
        ("pytest", &["plain", "real"], Some("real/pytest.exe")),
        ("go", &["dir", "real"], None),
        ("swift", &["shims", "real"], None),
    ]);
}
