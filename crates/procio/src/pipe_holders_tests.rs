// codechi:test zut
use crate::{open_pipe::OpenPipe, pipe_holders::pipe_holders, Holder};

#[test]
fn pipe_holders_selects_unique_other_processes_in_pid_order() {
    let fd = |pid, program: &str, pipe| OpenPipe { pid, program: program.into(), pipe };
    let sh = Holder { pid: 41, program: "sh".into() };
    let sleep = Holder { pid: 42, program: "sleep".into() };
    let cases = [
        ("none", vec![], vec![]),
        ("match", vec![fd(41, "sh", 7)], vec![sh.clone()]),
        ("own", vec![fd(40, "jin", 7)], vec![]),
        ("reserved", vec![fd(0, "kernel", 7), fd(1, "init", 8)], vec![]),
        ("two fds", vec![fd(41, "sh", 7), fd(41, "sh", 8)], vec![sh.clone()]),
        ("other pipe", vec![fd(41, "sh", 9)], vec![]),
        ("sorted", vec![fd(42, "sleep", 8), fd(41, "sh", 7)], vec![sh, sleep]),
    ];
    for (case, open, expected) in cases {
        assert_eq!(pipe_holders(&open, &[7, 8], 40), expected, "{case}");
    }
}
