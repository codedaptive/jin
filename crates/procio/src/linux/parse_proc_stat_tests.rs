use std::time::Duration;

use crate::linux::parse_proc_stat::parse_proc_stat;
use crate::process_row::ProcessRow;

#[test]
fn parse_proc_stat_reads_one_stat_line() {
    let cases = [
        ("plain", "1234 (bash) S 1000 1234 999 34816 1240 4194304 1234 5678 0 0 250 75 0 0 20 0 1 0 123456 12345678 1234\n",
            Some(ProcessRow { pid: 1234, ppid: 1000, pgid: 1234, zombie: false, cpu: Duration::from_millis(3250) })),
        ("comm with spaces and parentheses", "42 (a (b) c) R 1 40 41 0 -1 0 0 0 0 0 7 3 0 0 20 0 1 0 5 0 0",
            Some(ProcessRow { pid: 42, ppid: 1, pgid: 40, zombie: false, cpu: Duration::from_millis(100) })),
        ("zombie", "77 (sh) Z 42 42 7 0 -1 4227084 0 0 0 0 1 0 0 0 20 0 1 0 9 0 0",
            Some(ProcessRow { pid: 77, ppid: 42, pgid: 42, zombie: true, cpu: Duration::from_millis(10) })),
        ("dead", "77 (sh) X 42 42 7 0 -1 4227084 0 0 0 0 1 0 0 0 20 0 1 0 9 0 0",
            Some(ProcessRow { pid: 77, ppid: 42, pgid: 42, zombie: true, cpu: Duration::from_millis(10) })),
        ("empty", "", None),
        ("no parentheses", "1234 bash S 1 1 1", None),
        ("no closing parenthesis", "5 (x S 1 1 1 0 0 0 0 0 0 0 1 1", None),
        ("non-numeric pid", "abc (x) S 1 1 1 0 0 0 0 0 0 0 1 1", None),
        ("too few fields", "5 (x) S 1 1", None),
        ("non-numeric ppid", "5 (x) S x 1 1 0 0 0 0 0 0 0 1 1", None),
        ("non-numeric pgrp", "5 (x) S 1 x 1 0 0 0 0 0 0 0 1 1", None),
        ("non-numeric utime", "5 (x) S 1 1 1 0 0 0 0 0 0 0 x 1", None),
        ("non-numeric stime", "5 (x) S 1 1 1 0 0 0 0 0 0 0 1 x", None),
    ];
    for (name, input, expected) in cases {
        assert_eq!(parse_proc_stat(input), expected, "{name}");
    }
}
