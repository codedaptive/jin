// codechi:test zit
#![cfg(unix)]
use cjin_ting::{Ting, TingError};
use cjin_ting_cli::CliTing;
use std::os::unix::fs::PermissionsExt;
use std::time::Duration;

fn alive(pid: &str) -> bool {
    std::process::Command::new("kill").args(["-0", pid]).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().is_ok_and(|s| s.success())
}

fn gone(pid: &str) -> bool {
    (0..250).any(|_| {
        let ended = !alive(pid);
        if !ended {
            std::thread::sleep(Duration::from_millis(20));
        }
        ended
    })
}

#[test]
fn a_background_sync_ends_at_the_catch_up_end() {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("ccting");
    std::fs::write(&script, format!(
        "#!/bin/sh\nDIR={:?}\nif [ \"$1\" = sync ]; then\n    mkdir \"$DIR/sync-lock\" 2>/dev/null || exit 0\n    echo $$ > \"$DIR/syncpid\"\n    exec sleep 30\nfi\n[ \"$1 $2\" = \"checkpoint --json\" ] || exit 9\nif [ -f \"$DIR/syncpid\" ] && kill -0 \"$(cat \"$DIR/syncpid\")\" 2>/dev/null; then\n    touch \"$DIR/sync-alive-in-window\"\nfi\necho '{{\"pending\":1,\"fresh\":false}}'\nexit 3\n", dir.path()
    )).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let answer = CliTing::new(&script, dir.path()).with_catch_up(Duration::from_secs(1)).check_fresh();
    assert!(matches!(answer, Err(TingError::Other(ref why)) if why.contains("1 file pending")), "{answer:?}");
    assert!(dir.path().join("sync-alive-in-window").exists(), "the background sync was not running during the catch-up window");
    let pid = std::fs::read_to_string(dir.path().join("syncpid")).unwrap();
    assert!(gone(pid.trim()), "the background sync outlived the catch-up window");
}
