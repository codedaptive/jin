use super::parent_from_reads::parent_from_reads;
use std::cell::Cell;

#[test]
fn reads_short_only_when_full_is_missing() {
    for (full, short, expected, should_call) in [
        (Some(5), Some(7), Some(5), false),
        (None, Some(7), Some(7), true),
        (None, None, None, true),
    ] {
        let called = Cell::new(false);
        let parent = parent_from_reads(full, || {
            called.set(true);
            short
        });
        assert_eq!(parent, expected, "full {full:?}, short {short:?}");
        assert_eq!(called.get(), should_call, "full {full:?}, short {short:?}");
    }
}
