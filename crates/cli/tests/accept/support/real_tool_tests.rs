use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;

use super::{real_tool, write_file, World};

/// Writes `w.root/rel` with `text` and the given mode.
fn program(w: &World, rel: &str, text: &str, mode: u32) {
    write_file(&w.root, rel, text);
    fs::set_permissions(w.root.join(rel), fs::Permissions::from_mode(mode)).unwrap();
}

#[test]
fn finds_the_first_real_program_past_slot_shims() {
    let w = World::new();
    program(&w, "shims/cargo", "#!/bin/sh\nexec \"$(dirname \"$0\")/codeteam-slot\" cargo \"$@\"\n", 0o755);
    program(&w, "real/cargo", "#!/bin/sh\necho real cargo\n", 0o755);
    program(&w, "later/cargo", "#!/bin/sh\necho later cargo\n", 0o755);
    program(&w, "plain/pytest", "#!/bin/sh\necho not executable\n", 0o644);
    program(&w, "real/pytest", "#!/bin/sh\necho real pytest\n", 0o755);
    fs::create_dir_all(w.root.join("dir/go")).unwrap();

    // (name, the PATH folders in order, the program expected: a folder under the world, or None)
    let rows: [(&str, &[&str], Option<&str>); 6] = [
        ("cargo", &["shims", "real", "later"], Some("real/cargo")),
        ("cargo", &["later", "real"], Some("later/cargo")),
        ("cargo", &["shims"], None),
        ("pytest", &["plain", "real"], Some("real/pytest")),
        ("go", &["dir", "real"], None),
        ("swift", &["shims", "real"], None),
    ];
    for (name, folders, want) in rows {
        let path = env::join_paths(folders.iter().map(|f| w.root.join(f))).unwrap();
        let got = real_tool(name, &path);
        assert_eq!(got, want.map(|rel| w.root.join(rel)), "{name} on {folders:?}");
    }
}
