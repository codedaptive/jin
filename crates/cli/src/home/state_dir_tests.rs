use std::path::Path;
use super::state_dir;

#[test]
fn wo_cli_67_state_dir() {
    for (lad, windows, expected) in [
        (Some("/local"), true, "/local/ccjin"),
        (None, true, "/home/user/.local/state/ccjin"),
        (Some(""), true, "/home/user/.local/state/ccjin"),
        (Some("/local"), false, "/home/user/.local/state/ccjin"),
    ] {
        assert_eq!(state_dir(Path::new("/home/user"), lad.map(Path::new), windows), Path::new(expected), "{lad:?} {windows}");
    }
}
