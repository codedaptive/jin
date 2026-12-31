// codechi:test zit
#![cfg(unix)]

use std::time::{Duration, Instant};

macro_rules! listing_end_rows {
    ($(($name:ident, $expired:expr)),* $(,)?) => {$(
        #[test]
        fn $name() {
            let dir = tempfile::tempdir().unwrap();
            let mut command = std::process::Command::new("sh");
            command.current_dir(dir.path()).args(["-c", if $expired { "touch started" } else { "sleep 30" }]);
            let started = Instant::now();
            let end = if $expired { started - Duration::from_secs(1) } else { started + Duration::from_secs(1) };
            let ended = cjin_runner::run_bounded(&mut command, Some(end)).unwrap();
            let error = ended.output("x", "listing-timeout").unwrap_err();
            assert!(error.starts_with("4:"), "{error}");
            assert!(error.contains("tool fault: listing-timeout"), "{error}");
            assert!(!cjin_runner::at_bound(&error), "{error}");
            assert!(!dir.path().join("started").exists());
            assert!(started.elapsed() < Duration::from_secs(10));
        }
    )*};
}

listing_end_rows!((listing_end_expired_launches_nothing, true), (listing_end_stops_hung_command, false));
