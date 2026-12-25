use std::path::Path;

use crate::isolated::isolated;

const OWN: &str = "/private/var/folders/xy/T/.tmpAb12";
const SHARED: &str = "/Users/claude/.local/state/ccting";

#[test]
fn accepts_only_a_child_folder_apart_from_shared_state() {
    let rows: [(&str, &str, &str, &str, bool); 9] = [
        ("child", OWN, "/private/var/folders/xy/T/.tmpAb12/ting", SHARED, true),
        ("folder equals own", OWN, OWN, SHARED, false),
        ("folder outside own", OWN, "/private/var/folders/xy/T/.tmpZz99/ting", SHARED, false),
        ("folder equals shared", OWN, "/private/var/folders/xy/T/.tmpAb12/ting", "/private/var/folders/xy/T/.tmpAb12/ting", false),
        ("folder inside shared", OWN, "/private/var/folders/xy/T/.tmpAb12/ting/x", "/private/var/folders/xy/T/.tmpAb12/ting", false),
        ("shared inside folder", OWN, "/private/var/folders/xy/T/.tmpAb12/ting", "/private/var/folders/xy/T/.tmpAb12/ting/state", false),
        ("relative folder", OWN, "ting", SHARED, false),
        ("dotdot component", OWN, "/private/var/folders/xy/T/.tmpAb12/ting/../../../../../Users/claude/.local/state/ccting", SHARED, false),
        ("home with shared folder", "/Users/claude", SHARED, SHARED, false),
    ];
    for (label, own, folder, shared, want) in rows {
        assert_eq!(isolated(Path::new(own), Path::new(folder), Path::new(shared)), want, "{label}");
    }
}
