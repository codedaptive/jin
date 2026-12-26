// codechi:test zut
use super::is_executable;
use std::{fs, os::unix::fs::PermissionsExt};

#[test]
fn is_executable_when_any_execute_bit_is_set() {
    let dir = std::env::temp_dir().join(format!("is_executable-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let rows = [(0o644, false), (0o755, true), (0o744, true), (0o600, false)].map(|(mode, expected)| {
        let file = dir.join(format!("{mode:o}"));
        fs::write(&file, "x").unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(mode)).unwrap();
        (mode, is_executable(&fs::metadata(&file).unwrap()), expected)
    });
    fs::remove_dir_all(dir).unwrap();
    for (mode, actual, expected) in rows {
        assert_eq!(actual, expected, "{mode:o}");
    }
}
