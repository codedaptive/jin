use std::path::Path;

use crate::isolated::isolated;

#[test]
fn accepts_only_a_child_folder_apart_from_shared_state() {
    let base = Path::new(if cfg!(windows) { r"C:\" } else { "/" });
    let own = base.join("private/var/folders/xy/T/.tmpAb12");
    let shared = base.join("Users/claude/.local/state/ccting");
    let home = base.join("Users/claude");
    let ting = own.join("ting");
    let rows = [
        ("child", &own, ting.clone(), shared.clone(), true),
        ("folder equals own", &own, own.clone(), shared.clone(), false),
        ("folder outside own", &own, base.join("private/var/folders/xy/T/.tmpZz99/ting"), shared.clone(), false),
        ("folder equals shared", &own, ting.clone(), ting.clone(), false),
        ("folder inside shared", &own, ting.join("x"), ting.clone(), false),
        ("shared inside folder", &own, ting.clone(), ting.join("state"), false),
        ("relative folder", &own, "ting".into(), shared.clone(), false),
        ("dotdot component", &own, ting.join("../../../../../Users/claude/.local/state/ccting"), shared.clone(), false),
        ("home with shared folder", &home, shared.clone(), shared.clone(), false),
    ];
    for (label, own, folder, shared, want) in rows {
        assert_eq!(isolated(own, &folder, &shared), want, "{label}");
    }
}

#[cfg(windows)]
#[test]
fn holds_for_drive_unc_and_normalized_verbatim_folders() {
    const DRIVE: &str = r"C:\shared";
    const UNC: &str = r"\\server\share\own";
    const APART: &str = r"C:\Users\claude\.local\state\ccting";
    let rows = [
        ("drive child", DRIVE, r"C:\shared\x", APART, true),
        ("drive sibling", DRIVE, r"C:\shared-x", APART, false),
        ("unc child", UNC, r"\\server\share\own\x", APART, true),
        ("unc child of another share", UNC, r"\\server\other\own\x", APART, false),
        ("unc child equals shared", UNC, r"\\server\share\own\x", r"\\server\share\own\x", false),
        ("verbatim drive child", DRIVE, r"\\?\C:\shared\x", APART, true),
        ("verbatim drive child equals shared", DRIVE, r"\\?\C:\shared\x", r"C:\shared\x", false),
        ("verbatim drive child inside shared", DRIVE, r"\\?\C:\shared\x\y", r"C:\shared\x", false),
        ("verbatim unc child", UNC, r"\\?\UNC\server\share\own\x", APART, true),
        ("verbatim unc child equals shared", UNC, r"\\?\UNC\server\share\own\x", r"\\server\share\own\x", false),
        ("verbatim unc child inside shared", UNC, r"\\?\UNC\server\share\own\x\y", r"\\server\share\own\x", false),
    ];
    for (label, own, folder, shared, want) in rows {
        let own = plain_path::plain(Path::new(own));
        let folder = plain_path::plain(Path::new(folder));
        let shared = plain_path::plain(Path::new(shared));
        if !want && shared != Path::new(APART) {
            assert!(folder != own && folder.starts_with(&own), "{label}");
            assert!(folder.starts_with(&shared), "{label}");
        }
        assert_eq!(isolated(&own, &folder, &shared), want, "{label}");
    }
}
