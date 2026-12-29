use crate::trace_spec::trace_spec;
use procio::{Cmd, RunSpec};
use std::path::PathBuf;
use std::time::Duration;

#[test]
fn a_traced_run_has_its_limit_and_no_hang_window() {
    let rows = [
        ("one second", Duration::from_secs(1)),
    ];
    for (name, limit) in rows {
        let expected = RunSpec {
            cmd: Cmd::new("p"),
            log: PathBuf::from("log"),
            stderr_log: None,
            limit: Some(limit),
            hang_window: Duration::ZERO,
            kill_grace: Duration::from_secs(2),
            tick: Duration::from_millis(50),
            alive_every: None,
            pass_through: false,
        };
        let built = trace_spec(Cmd::new("p"), PathBuf::from("log"), limit);
        assert_eq!(built, expected, "{name}");
    }
}
