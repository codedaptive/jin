// codechi:test zit
#[cfg(unix)]
#[test]
fn a_requested_stop_before_the_limit_is_ended_by_jin() {
    use cjin_tracer::{Traced, Tracer};
    use cjin_tracer_procio::Procio;
    use std::ffi::OsStr;
    use std::path::Path;
    use std::time::{Duration, Instant};

    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().canonicalize().unwrap();
    let args = ["-c".into(), "echo ready > ready; sleep 30".into()];
    let tools = cfg!(target_os = "macos").then(|| Path::new("/opt/homebrew/bin"));
    let fake = tracer_fake::Fake::new([Traced { told: true, ended_by_jin: true, ..Default::default() }]);
    let fake_run = fake.trace(OsStr::new("sh"), &args, &dir, &[], &[], Duration::from_secs(60), tools);
    let ready = dir.join("ready");
    let stop = std::thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(30);
        while !ready.is_file() {
            assert!(Instant::now() < deadline, "traced program did not start");
            std::thread::sleep(Duration::from_millis(20));
        }
        cjin_tracer_procio::request_stop();
    });
    let real_run = Procio.trace(OsStr::new("sh"), &args, &dir, &[], &[], Duration::from_secs(60), tools);
    stop.join().unwrap();
    for run in [fake_run, real_run] {
        assert!(run.told, "{} {}", run.why, run.output);
        assert!(run.ended_by_jin);
    }
}
