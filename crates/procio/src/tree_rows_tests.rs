use std::time::Duration;

use crate::process_row::ProcessRow;
use crate::tree_rows::tree_rows;

type Case<'a> = (&'a str, Option<&'a [ProcessRow]>, bool, Option<&'a [ProcessRow]>);

fn row(pid: u32, zombie: bool) -> ProcessRow {
    ProcessRow { pid, ppid: 1, pgid: 100, zombie, cpu: Duration::ZERO }
}

#[test]
fn rows_are_kept_only_from_a_table_listed_at_once() {
    let ended_root = [row(100, true)];
    let cases: [Case; 5] = [
        ("listed at once keeps the rows", Some(&ended_root), true, Some(&ended_root)),
        ("listed at once keeps an empty table", Some(&[]), true, Some(&[])),
        ("listed over time reads again", Some(&ended_root), false, None),
        ("listed over time, empty, reads again", Some(&[]), false, None),
        ("no rows given reads in either case", None, true, None),
    ];
    for (name, initial, listed_at_once, expected) in cases {
        assert_eq!(tree_rows(initial, listed_at_once), expected, "{name}");
    }
}
