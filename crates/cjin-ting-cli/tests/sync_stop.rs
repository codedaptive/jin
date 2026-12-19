// codechi:test zit
#![cfg(unix)]
use cjin_ting::Ting;
use cjin_ting_cli::CliTing;
use std::os::unix::fs::PermissionsExt;
use std::time::Duration;

fn alive(pid: &str) -> bool {
    std::process::Command::new("kill").args(["-0", pid]).status().is_ok_and(|s| s.success())
}

fn ended(pid: &str) -> bool {
    let output = std::process::Command::new("ps").args(["-o", "stat=", "-p", pid]).output().unwrap();
    let state = String::from_utf8_lossy(&output.stdout);
    !alive(pid) || state.trim().is_empty() || state.trim().starts_with('Z')
}

#[test]
fn a_stop_ends_a_running_background_sync_before_the_ting_is_dropped() {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("ccting");
    std::fs::write(&script, format!(
        "#!/bin/sh\nDIR={:?}\nif [ \"$1\" = sync ]; then\n    mkdir \"$DIR/sync-lock\" 2>/dev/null || exit 0\n    echo $$ > \"$DIR/syncpid\"\n    sleep 30 &\n    echo $! > \"$DIR/grandpid\"\n    wait\nfi\n[ \"$1 $2\" = \"checkpoint --json\" ] || exit 9\nif [ -s \"$DIR/grandpid\" ]; then\n    echo '{{\"pending\":0,\"fresh\":true}}'\n    exit 0\nfi\necho '{{\"pending\":1,\"fresh\":false}}'\nexit 3\n", dir.path()
    )).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let ting = CliTing::new(&script, dir.path()).with_catch_up(Duration::from_secs(20));
    ting.check_fresh().unwrap();
    let sync_pid = std::fs::read_to_string(dir.path().join("syncpid")).unwrap().trim().to_string();
    let grand_pid = std::fs::read_to_string(dir.path().join("grandpid")).unwrap().trim().to_string();
    assert!(alive(&sync_pid), "the background sync was not running before the stop");
    assert!(alive(&grand_pid), "the sync's child was not running before the stop");
    cjin_runner::request_stop();
    drop(ting);
    assert!(ended(&sync_pid), "the background sync outlived CliTing's drop");
    assert!(ended(&grand_pid), "the sync's child outlived CliTing's drop");
}
