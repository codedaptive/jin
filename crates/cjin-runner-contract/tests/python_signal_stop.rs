// codechi:test validation
#![cfg(unix)]
#[path = "python/fixture.rs"]
mod fixture;
use cjin_cases::TestCase;
use cjin_runner::{RunError, Runner};
use cjin_runner_pytest::Pytest;
use std::{fs, thread, time::{Duration, Instant}};

#[test]
fn python_signal_stop_keeps_only_finished_tests() {
    fixture::fixture("pytest", &["sample/test_a.py"], |ctx| {
        let top = ctx.evaluator.top();
        fs::write(top.join("sample/test_a.py"), r#"import time
from pathlib import Path

def test_one():
    pass

def test_two():
    Path(__file__).with_name('started').touch()
    time.sleep(60)
"#).unwrap();
        let config = &ctx.config.runners[0];
        let one = TestCase::parse("r:sample/test_a.py::test_one", config).unwrap();
        let two = TestCase::parse("r:sample/test_a.py::test_two", config).unwrap();
        let marker = top.join("sample/started");
        let stopper = thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(15);
            while !marker.exists() {
                assert!(Instant::now() < deadline, "second test did not start");
                thread::sleep(Duration::from_millis(10));
            }
            let requested = Instant::now();
            cjin_runner::request_stop();
            requested
        });
        let result = Pytest::new(ctx).run_file(&[&one, &two]);
        assert!(stopper.join().unwrap().elapsed() < Duration::from_secs(10));
        let Err(RunError::Bounded { message, kept }) = result else { panic!("{result:?}") };
        assert!(cjin_runner::ended_by_stop(&message), "{message}");
        assert_eq!(kept[0].as_ref().map(|r| r.outcome.as_str()), Some("pass"), "{kept:?}");
        assert!(kept[1].is_none(), "{kept:?}");
    });
}
