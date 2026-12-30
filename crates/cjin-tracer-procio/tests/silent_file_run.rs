// codechi:test zit
use cjin_tracer::Tracer;
use cjin_tracer_procio::Procio;
use std::ffi::OsStr;
use std::time::Duration;

#[cfg(any(unix, windows))]
#[test]
fn silent_multi_case_run_finishes_within_its_summed_limit() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().canonicalize().unwrap();
    #[cfg(unix)]
    let (program, args) = (
        "sh",
        ["-c", "printf 'running 3 tests\n'; sleep 7; printf 'test a ... ok\ntest b ... ok\ntest c ... ok\n'"].map(String::from).to_vec(),
    );
    #[cfg(windows)]
    let (program, args) = (
        "powershell.exe",
        ["-NoProfile", "-NonInteractive", "-Command", "Write-Output 'running 3 tests'; Start-Sleep -Seconds 7; Write-Output 'test a ... ok'; Write-Output 'test b ... ok'; Write-Output 'test c ... ok'"]
            .map(String::from).to_vec(),
    );
    let run = Procio.trace(
        OsStr::new(program), &args, &dir, &[], &[], Duration::from_secs(15), None,
    );
    assert_eq!(run.code, Some(0), "{} {}", run.why, run.output);
    assert!(run.over_limit.is_none(), "{} {}", run.why, run.output);
    assert!(run.output.contains("test c ... ok"), "{} {}", run.why, run.output);
}
