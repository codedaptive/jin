// codechi:test zit
#![cfg(unix)]

use procio::{run_logged_measured, Cmd, Outcome, RunSpec};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::FileTypeExt;
use std::process::Command;
use std::time::Duration;

#[test]
fn config_fifo_is_a_bad_config_fault_without_waiting() {
    for args in [
        &["init"][..],
        &["new-test", "tests/example.rs", "--level", "zit", "--print"][..],
    ] {
        let dir = tempfile::tempdir().unwrap();
        let top = dir.path();
        assert!(Command::new("git").current_dir(top).args(["init", "-q"]).status().unwrap().success());
        std::fs::write(top.join("tracked"), "fixture\n").unwrap();
        for command in [
            &["add", "tracked"][..],
            &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "fixture"][..],
        ] {
            assert!(Command::new("git").current_dir(top).args(command).status().unwrap().success());
        }
        let path = top.join("jin.toml");
        let fifo = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
        // SAFETY: fifo is a valid NUL-terminated pathname and the mode is valid.
        assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
        let mut cmd = Cmd::new(env!("CARGO_BIN_EXE_cjin"));
        cmd.args = args.iter().map(|arg| (*arg).into()).collect();
        cmd.cwd = Some(top.into());
        cmd.env_remove = vec!["CJIN_CONFIG".into()];
        cmd.env = vec![
            ("HOME".into(), top.as_os_str().into()),
            ("CJIN_STATE_DIR".into(), top.join("state").into_os_string()),
        ];
        let log = top.join("output.log");
        let mut spec = RunSpec::new(cmd, log.clone());
        spec.limit = Some(Duration::from_secs(15));
        spec.tick = Duration::from_millis(100);
        spec.kill_grace = Duration::from_millis(200);
        let result = run_logged_measured(&spec).run;
        let output = std::fs::read_to_string(log).unwrap();
        assert_eq!(result.outcome, Outcome::Exited { code: 4 }, "{args:?}: {result:?}\n{output}");
        assert!(output.contains("tool fault: bad-config"), "{args:?}: {output}");
        assert!(output.contains("jin.toml"), "{args:?}: {output}");
        assert!(std::fs::symlink_metadata(path).unwrap().file_type().is_fifo(), "{args:?}");
    }
}
