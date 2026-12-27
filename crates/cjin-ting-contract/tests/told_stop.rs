// codechi:test zit
#![cfg(unix)]

use cjin_ting::{NotReady, StopKind, Ting, TingError};
use cjin_ting_cli::CliTing;
use std::os::unix::fs::PermissionsExt;
use std::time::{Duration, Instant};
use ting_fake::Stopped;

#[test]
fn told_stop_during_status_is_shared_by_cli_and_stand_in() {
    let dir = tempfile::tempdir().unwrap();
    let program = dir.path().join("ccting");
    std::fs::write(&program, "#!/bin/sh\n[ \"$1\" = status ] || exit 2\necho $$ > \"${0%/*}/pid\"\nexec sleep 300\n").unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
    let pid = dir.path().join("pid");
    let stopper = std::thread::spawn(move || {
        let limit = Instant::now() + Duration::from_secs(15);
        while Instant::now() < limit {
            if std::fs::read_to_string(&pid).is_ok_and(|s| !s.trim().is_empty()) {
                cjin_runner::request_stop();
                return true;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        cjin_runner::request_stop();
        false
    });
    let cli = CliTing::new(program, dir.path()).with_ready_bound(Duration::from_secs(120));
    let answer = cli.ready();
    assert!(stopper.join().unwrap(), "status did not start");
    let text = match &answer {
        Err(NotReady::Stopped(StopKind::Told, text, _)) => text.clone(),
        other => panic!("expected a told stop, got {other:?}"),
    };
    assert!(text.contains(&format!("ccting status --json {}", dir.path().display())), "{text}");
    let fake = Stopped { kind: StopKind::Told, text: text.clone() };
    assert_eq!(fake.ready(), answer);
    let end = Instant::now() + Duration::from_secs(3600);
    assert_eq!(fake.declared_all(&["x".into()], "", end), Err(TingError::Stopped(StopKind::Told, text)));
    assert!(matches!(cli.declared_all(&["x".into()], "", end), Err(TingError::Stopped(StopKind::Told, _))));
}
