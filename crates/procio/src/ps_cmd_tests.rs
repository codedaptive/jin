use std::ffi::OsString;
use std::time::Duration;

use crate::ps_cmd::ps_cmd;
use crate::Cmd;

#[test]
fn reads_five_headerless_columns_of_every_process_with_a_timeout() {
    let args: Vec<OsString> = vec!["-A".into(), "-o".into(), "pid=,ppid=,pgid=,stat=,time=".into()];
    assert_eq!(ps_cmd(), Cmd { args, timeout: Some(Duration::from_secs(10)), ..Cmd::new("ps") });
}
