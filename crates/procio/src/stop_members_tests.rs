// codechi:test zut
use super::{ProcessRow, stop_members};
use std::time::Duration;

#[test]
fn membership_depends_on_whether_the_root_pid_is_still_held() {
    let row = |pid, ppid, pgid, zombie| ProcessRow { pid, ppid, pgid, zombie, cpu: Duration::ZERO };
    let rows = [row(11, 10, 11, false), row(12, 11, 11, false), row(13, 10, 10, true), row(14, 1, 10, false)];
    for (name, recorded, known, expected) in [
        ("live tree and group", None, vec![], vec![11, 12, 14]),
        ("reaped root", Some(&[20, 21][..]), vec![21, 22], vec![20, 21, 22]),
        ("reaped without records", Some(&[][..]), vec![0, 1, 10, 22], vec![22]),
        ("reserved and root ids", None, vec![0, 1, 10], vec![11, 12, 14]),
    ] {
        let mut actual = stop_members(&rows, 10, recorded, known);
        actual.sort_unstable();
        assert_eq!(actual, expected, "{name}");
    }
}
