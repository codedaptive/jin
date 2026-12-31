// codechi:test zit
#![cfg(unix)]

use cjin_tracer::Tracer;
use cjin_tracer_procio::Procio;
use std::ffi::OsStr;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

#[test]
fn procio_makes_the_run_scratch_tmpdir_under_the_callers_tmpdir() {
    let Some(dir) = std::env::var_os("CJIN_SCRATCH_TMPDIR_FIXTURE").map(PathBuf::from) else {
        let dir = tempfile::tempdir().unwrap();
        let output = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "procio_makes_the_run_scratch_tmpdir_under_the_callers_tmpdir"])
            .env("CJIN_SCRATCH_TMPDIR_FIXTURE", dir.path())
            .env("TMPDIR", dir.path())
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"));
        return;
    };

    let run = Tracer::trace(
        &Procio,
        OsStr::new("sh"),
        &["-c".into(), r#"printf '%s' "$TMPDIR""#.into()],
        &dir,
        &[],
        &[],
        Duration::from_secs(30),
        None,
    );
    assert_eq!(run.code, Some(0), "{}", run.why);
    let base = plain_path::canonical(&dir, |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    assert!(run.output.starts_with(&format!("{}/cj-", base.display())), "{}", run.output);
}
