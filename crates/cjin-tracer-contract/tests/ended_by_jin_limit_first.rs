// codechi:test zit
#[cfg(unix)]
#[test]
fn a_stop_after_the_limit_is_not_ended_by_jin() {
    use cjin_tracer::{Traced, Tracer};
    use cjin_tracer_procio::Procio;
    use std::ffi::OsStr;
    use std::path::Path;
    use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
    use std::time::{Duration, Instant};

    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().canonicalize().unwrap();
    let args = ["-c".into(), "trap '' TERM; echo ready > ready; while :; do echo alive; sleep 0.1; done".into()];
    let tools = cfg!(target_os = "macos").then(|| Path::new("/opt/homebrew/bin"));
    let fake = tracer_fake::Fake::new([Traced { over_limit: true, ..Default::default() }]);
    let fake_run = fake.trace(OsStr::new("sh"), &args, &dir, &[], &[], Duration::from_secs(1), tools);
    let ready = dir.join("ready");
    let finished = Arc::new(AtomicBool::new(false));
    let stop_finished = Arc::clone(&finished);
    let stop = std::thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(30);
        while !ready.is_file() {
            assert!(Instant::now() < deadline, "traced program did not start");
            std::thread::sleep(Duration::from_millis(20));
        }
        std::thread::sleep(Duration::from_millis(1500));
        cjin_tracer_procio::request_stop();
        assert!(!stop_finished.load(Ordering::SeqCst), "run finished before the stop request");
    });
    let real_run = Procio.trace(OsStr::new("sh"), &args, &dir, &[], &[], Duration::from_secs(1), tools);
    finished.store(true, Ordering::SeqCst);
    stop.join().unwrap();
    for run in [fake_run, real_run] {
        assert!(run.over_limit, "{} {}", run.why, run.output);
        assert!(!run.ended_by_jin);
    }
}
