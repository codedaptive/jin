// codechi:test zit
#![cfg(unix)]
use crate::common;

use cjin_ting::{NotReady, Ting, TingError};
use cjin_ting_cli::CliTing;
use common::{script, Holder};

#[test]
fn reach_reports_whether_ting_read_all_input() {
    let files: Vec<String> = (0..5000).map(|n| format!("src/{n:040x}.rs")).collect();
    let answer = r#"{"affectedTests":[],"completeness":{"complete":true,"reasons":[]}}"#;
    for (label, body, count, expected) in [
        ("writer running", "exec 3<&0\nsleep 60 <&3 3<&- >/dev/null 2>&1 &\necho $! > \"$0.pid\"\n", 5000, Some("ccting ended without reading all the files it was given")),
        ("all read", "cat > /dev/null\n", 3, None),
        ("nonzero exit", "exec 0<&-\necho boom >&2\nexit 3\n", 5000, Some("exit status: 3: boom")),
        ("writer failed", "exec 0<&-\n", 5000, Some("ccting ended without reading all the files it was given")),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let program = script(dir.path(), &format!("{body}echo '{answer}'"));
        let result = CliTing::new(program, dir.path()).reach(&files[..count]);
        let holder = if label == "writer running" {
            Some(Holder(std::fs::read_to_string(dir.path().join("ccting.pid")).unwrap().trim().to_string()))
        } else {
            None
        };
        drop(holder);
        match expected {
            Some(message) => assert_eq!(result, Err(TingError::NotReady(NotReady::Failed(message.into()))), "{label}"),
            None => assert!(result.is_ok(), "{label}: {result:?}"),
        }
    }
}
