use std::time::Duration;

use crate::parse_process_table::parse_process_table;
use crate::process_row::ProcessRow;

#[test]
fn reads_macos_and_linux_rows() {
    let text = "    1     0     1 Ss    115:47.33\n  412     1   412 S+    0:00.03\n 9001   412   412 R     00:01:02\n";
    assert_eq!(
        parse_process_table(text),
        [
            ProcessRow { pid: 1, ppid: 0, pgid: 1, zombie: false, cpu: Duration::from_millis(6_947_330) },
            ProcessRow { pid: 412, ppid: 1, pgid: 412, zombie: false, cpu: Duration::from_millis(30) },
            ProcessRow { pid: 9001, ppid: 412, pgid: 412, zombie: false, cpu: Duration::from_secs(62) },
        ]
    );
}

#[test]
fn a_stat_starting_with_z_is_a_zombie() {
    let rows = parse_process_table("10 1 10 Z+ 0:00.00\n11 1 11 SZ 0:00.00\n");
    assert_eq!(rows.iter().map(|row| row.zombie).collect::<Vec<_>>(), [true, false]);
}

#[test]
fn malformed_lines_are_skipped() {
    let text = concat!(
        "\nPID PPID PGID STAT TIME\n",
        "10 1 S 0:00.00\n",
        "11 1 11 S 0:00.00 extra\n",
        "x 1 1 S 0:00.00\n",
        "14 1 g S 0:00.00\n",
        "12 1 12 S nope\n",
        "13 1 7 S 0:01.00\n",
    );
    assert_eq!(
        parse_process_table(text),
        [ProcessRow { pid: 13, ppid: 1, pgid: 7, zombie: false, cpu: Duration::from_secs(1) }]
    );
}
