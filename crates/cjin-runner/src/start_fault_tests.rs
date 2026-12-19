use std::io::{Error, ErrorKind};
use std::process::Command;

#[test]
fn start_fault_distinguishes_missing_and_failed_tools() {
    let mut command = Command::new("/no/such/dir/tool");
    command.arg("-vV");
    for (kind, expected) in [
        (ErrorKind::NotFound,
         "4:/no/such/dir/tool: /no/such/dir/tool -vV: not installed\ntool fault: tool-missing; slower path: /no/such/dir/tool installed, then the same command"),
        (ErrorKind::PermissionDenied,
         "4:/no/such/dir/tool: /no/such/dir/tool -vV: permission denied\ntool fault: tool-failed; slower path: /no/such/dir/tool -vV run by hand until it answers, then the same command"),
    ] {
        assert_eq!(crate::start_fault(&command, Error::from(kind)), expected, "{kind:?}");
    }
}
