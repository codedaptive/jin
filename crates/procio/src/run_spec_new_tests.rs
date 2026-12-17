use std::path::PathBuf;
use std::time::Duration;

use crate::run_spec::RunSpec;
use crate::Cmd;

#[test]
fn defaults_follow_the_spec() {
    let spec = RunSpec::new(Cmd::new("cargo"), PathBuf::from("/tmp/out.log"));
    assert_eq!(
        spec,
        RunSpec {
            cmd: Cmd::new("cargo"),
            log: PathBuf::from("/tmp/out.log"),
            stderr_log: None,
            limit: None,
            hang_window: Duration::from_secs(600),
            quiet: None,
            kill_grace: Duration::from_secs(15),
            tick: Duration::from_secs(1),
            alive_every: Some(Duration::from_secs(60)),
            pass_through: false,
        }
    );
}
