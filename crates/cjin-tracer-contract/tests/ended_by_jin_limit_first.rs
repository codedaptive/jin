// codechi:test zit
#[cfg(unix)]
#[test]
fn a_run_over_its_limit_is_not_ended_by_jin() {
    use cjin_tracer::{Traced, Tracer};
    use cjin_tracer_procio::Procio;
    use std::ffi::OsStr;
    use std::path::Path;
    use std::time::{Duration, Instant};

    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().canonicalize().unwrap();
    let args = ["-c".into(), "trap '' TERM; while :; do echo alive; sleep 0.1; done".into()];
    let tools = cfg!(target_os = "macos").then(|| Path::new("/opt/homebrew/bin"));
    let limit = Duration::from_secs(1);
    let fake = tracer_fake::Fake::new([Traced { over_limit: Some(Instant::now()), ..Default::default() }]);
    let fake_run = fake.trace(OsStr::new("sh"), &args, &dir, &[], &[], limit, tools);
    let before = Instant::now();
    let real_run = Procio.trace(OsStr::new("sh"), &args, &dir, &[], &[], limit, tools);
    let after = Instant::now();
    let met = real_run.over_limit.expect(&real_run.why);
    assert!((before + limit..=after - real_run.wall + limit).contains(&met), "{} {}", real_run.why, real_run.output);
    assert!(real_run.wall >= limit);
    for run in [fake_run, real_run] {
        assert!(run.over_limit.is_some(), "{} {}", run.why, run.output);
        assert!(!run.ended_by_jin);
    }
}
