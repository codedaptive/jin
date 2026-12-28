// codechi:test zit
#![cfg(unix)]
use std::os::unix::fs::PermissionsExt;

#[test]
fn a_tool_that_cannot_start_is_the_tool_fault_naming_it() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("absent-tool").display().to_string();
    let locked = dir.path().join("locked-tool");
    std::fs::write(&locked, "#!/bin/sh\necho never\n").unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o644)).unwrap();
    let locked = locked.display().to_string();
    let rows = [
        (missing.clone(), format!(
            "4:{missing}: {missing} -vV: not installed\ntool fault: tool-missing; slower path: {missing} installed, then the same command"
        )),
        (locked.clone(), format!(
            "4:{locked}: {locked} -vV: Permission denied (os error 13)\ntool fault: tool-failed; slower path: {locked} -vV run by hand until it answers, then the same command"
        )),
    ];
    for (program, expected) in rows {
        for merged in [false, true] {
            let command = procio::Cmd { args: vec!["-vV".into()], ..procio::Cmd::new(&program) };
            let result = if merged {
                cjin_runner::run_bounded_merged(&command)
            } else {
                cjin_runner::run_bounded(&command)
            };
            assert_eq!(result.err().map(|met| met.fault.error(&met.cause)).as_deref(), Some(expected.as_str()), "{program} merged={merged}");
        }
    }
}
