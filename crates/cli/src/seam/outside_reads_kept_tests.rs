use super::outside_entries::outside_entries;
use super::outside_reads::OutsideReads;
use crate::integration::scratch_repo::Scratch;
use crate::record::adhoc_check;
use checks::Check;
use receipts::OutsideEntry;

fn naming(entries: &[&str]) -> Check {
    Check { outside: entries.iter().map(|entry| (*entry).to_string()).collect(), ..adhoc_check(&["true".to_string()]) }
}

/// What runners reads for `entries` now, with nothing kept.
fn read_now(entries: &[&str], top: &std::path::Path) -> Vec<OutsideEntry> {
    outside_entries(runners::outside_state(&naming(entries), top).unwrap())
}

#[test]
fn kept_serves_a_kept_read_and_reads_only_what_it_has_not_kept() {
    let dir = Scratch::new();
    dir.write("first.txt", "one\n");
    dir.write("second.txt", "two\n");
    let mut reads = OutsideReads::default();
    let first = reads.kept(&naming(&["first.txt"]), &dir.0).unwrap();
    dir.write("first.txt", "changed\n");
    dir.write("second.txt", "changed too\n");
    let first_now = read_now(&["first.txt"], &dir.0);
    assert_ne!(first, first_now, "the file's change shows in a read made now");
    let second_now = read_now(&["second.txt"], &dir.0);
    // Each row: case, the check's outside entries, the states kept() gives, in the declared order.
    let rows = [
        ("the same check again: the first read", vec!["first.txt"], first.clone()),
        (
            "a check naming a second entry, then the first: a read of the second now, the kept first",
            vec!["second.txt", "first.txt"],
            [second_now, first].concat(),
        ),
    ];
    for (case, entries, expected) in rows {
        assert_eq!(reads.kept(&naming(&entries), &dir.0).unwrap(), expected, "{case}");
    }
}
