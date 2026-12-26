use super::record_with;
use crate::Written;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

const TICK: Duration = Duration::from_nanos(100);

fn written(secs: u64, nanos: u32, identity: (u64, u64)) -> Written {
    Written { changed: UNIX_EPOCH + Duration::new(secs, nanos), identity, size: 5, mode: 0o644 }
}

#[test]
fn records_sub_second_stamps_at_once_and_whole_second_ones_only_when_unchanged_after_the_wait() {
    let sub = written(1_700_000_000, 250_000_000, (1, 2));
    let whole = written(1_700_000_000, 0, (1, 2));
    let ahead = written(1_700_003_600, 0, (1, 2));
    let half = UNIX_EPOCH + Duration::new(1_700_000_000, 500_000_000);
    let on = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    let wait = Duration::from_nanos(1_500_000_001);
    let rows = [
        ("sub-second stamp", half, sub, Some(sub), true, 1, vec![]),
        ("whole-second stamp unchanged", half, whole, Some(whole), true, 2, vec![wait]),
        ("whole-second stamp changed after the wait", half, whole, Some(written(1_700_000_001, 0, (1, 2))), false, 2,
            vec![wait]),
        ("whole-second identity changed after the wait", half, whole, Some(written(1_700_000_000, 0, (1, 3))), false, 2,
            vec![wait]),
        ("whole-second file gone after the wait", half, whole, None, false, 2, vec![wait]),
        ("whole-second stamp equal to the clock", on, whole, Some(whole), true, 2, vec![Duration::from_nanos(2_000_000_001)]),
        ("whole-second stamp one hour ahead", half, ahead, Some(ahead), false, 1, vec![]),
    ];
    for (label, start, first, second, kept, reads, sleeps) in rows {
        let path = PathBuf::from("out/built");
        let count = Cell::new(0);
        let read = |_: &Path| {
            count.set(count.get() + 1);
            if count.get() == 1 { Some(first) } else { second }
        };
        let clock = Cell::new(start);
        let slept = RefCell::new(Vec::new());
        let sleep = |wait: Duration| {
            slept.borrow_mut().push(wait);
            clock.set(clock.get() + wait + TICK);
        };
        let records = record_with([path.clone()], &read, &|| clock.get(), &sleep);
        assert_eq!(records.get(&path), kept.then_some(&first), "{label}");
        assert_eq!(count.get(), reads, "{label}: reads");
        assert_eq!(*slept.borrow(), sleeps, "{label}: sleeps");
    }
}

#[test]
fn drops_a_whole_second_stamp_an_hour_ahead_without_lengthening_the_wait_for_the_others() {
    let old = written(1_700_000_000, 0, (1, 2));
    let ahead = written(1_700_003_600, 0, (3, 4));
    let reads = RefCell::new(Vec::new());
    let read = |path: &Path| {
        reads.borrow_mut().push(path.to_path_buf());
        Some(if path == Path::new("out/old") { old } else { ahead })
    };
    let clock = Cell::new(UNIX_EPOCH + Duration::new(1_700_000_000, 500_000_000));
    let slept = RefCell::new(Vec::new());
    let sleep = |wait: Duration| {
        slept.borrow_mut().push(wait);
        clock.set(clock.get() + wait + TICK);
    };
    let records = record_with([PathBuf::from("out/old"), PathBuf::from("out/ahead")], &read, &|| clock.get(), &sleep);
    assert_eq!(records, BTreeMap::from([(PathBuf::from("out/old"), old)]));
    assert_eq!(*slept.borrow(), vec![Duration::from_nanos(1_500_000_001)]);
    assert_eq!(*reads.borrow(), ["out/old", "out/ahead", "out/old"].map(PathBuf::from));
}
