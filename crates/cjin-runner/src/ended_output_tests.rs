use crate::Ended;
use std::process::ExitStatus;
use std::time::Duration;

#[test]
fn output_distinguishes_a_stop_from_a_bound_or_build_limit() {
    for (status, bounded, stopped, expected) in [
        (Some(ExitStatus::default()), false, false, Ok("listing")),
        (None, false, false, Err("30 s")),
        (None, true, false, Err("--within")),
        (None, false, true, Err("next call")),
        (None, true, true, Err("next call")),
    ] {
        let ended = Ended {
            status, bounded, stopped, held: false, limit: Duration::from_secs(30),
            stdout: "listing".into(), stderr: String::new(),
        };
        let result = ended.output("swift test");
        match expected {
            Ok(text) => assert_eq!(result.as_deref(), Ok(text)),
            Err(token) => {
                let message = result.unwrap_err();
                assert!(message.contains("swift test") && message.contains(token), "{message}");
                assert_eq!(message.starts_with("4:"), token == "--within", "{message}");
            }
        }
    }
}
