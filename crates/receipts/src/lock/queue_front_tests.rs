use std::fs;

use super::queue_front;

#[test]
fn an_older_live_pid_blocks_unless_its_start_changed() {
    let dir = tempfile::tempdir().unwrap();
    let pid = std::process::id();
    let older = dir.path().join(format!("00000000000000000001-{pid:010}-0000000000"));
    let ours = dir.path().join("00000000000000000002-0000000001-0000000000");
    let known = cfg!(any(target_os = "macos", target_os = "linux", windows));
    for (contents, first) in [(String::new(), false), (pid.to_string(), false), (format!("{pid} 18446744073709551615"), known)] {
        fs::write(&older, &contents).unwrap();
        assert_eq!(queue_front(dir.path(), &ours).unwrap(), first, "{contents}");
        assert_eq!(older.exists(), !first);
    }
}
