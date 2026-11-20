use std::ffi::OsString;
use std::num::NonZeroU32;
use std::time::Duration;

use crate::group_kill_cmd::group_kill_cmd;
use crate::Cmd;

#[test]
fn kills_the_group_named_by_its_negative_id() {
    let pgid = NonZeroU32::new(4242).unwrap();
    let args: Vec<OsString> = ["-KILL", "--", "-4242"].iter().map(OsString::from).collect();
    let expected = Cmd { args, timeout: Some(Duration::from_secs(10)), ..Cmd::new("kill") };
    assert_eq!(group_kill_cmd(pgid), expected);
}
