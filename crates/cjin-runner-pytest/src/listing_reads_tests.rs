// codechi:test zut
use super::listing_reads;
use cjin_rows::{ReadRows, Row, WT};

#[test]
fn listing_reads_append_each_untracked_file_once() {
    let tracked = Row::new(WT, "test_main.py", "tracked");
    let local = Row::new(WT, "scratch/local.py", "h");
    for (rows, untracked, expected) in [
        (vec![tracked.clone()], vec!["scratch/local.py"], vec![tracked.clone(), local.clone()]),
        (vec![], vec!["scratch/local.py", "scratch/local.py"], vec![local]),
        (vec![tracked.clone()], vec![], vec![tracked]),
    ] {
        let read = ReadRows {
            rows,
            untracked: untracked.iter().copied().map(String::from).collect(),
            outputs: Default::default(),
        };
        assert_eq!(listing_reads(read, &|name| Row::new(WT, name, "h")), expected, "{untracked:?}");
    }
}
