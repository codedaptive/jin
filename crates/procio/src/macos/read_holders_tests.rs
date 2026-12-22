// codechi:test zut
use super::list;
use libc::c_int;
use std::cell::Cell;

#[test]
fn list_grows_until_the_reader_leaves_room() {
    for (case, total, reads) in [
        ("error", -1, 1),
        ("empty", 0, 1),
        ("fits", 10, 1),
        ("one short of full", 63, 2),
        ("full", 64, 2),
        ("grows twice", 200, 3),
    ] {
        let calls = Cell::new(0);
        let rows = list(0u32, |rows: &mut [u32], bytes: c_int| {
            calls.set(calls.get() + 1);
            assert_eq!(bytes as usize, rows.len() * 4, "{case}");
            if total < 0 {
                return -1;
            }
            let count = (total as usize).min(rows.len());
            for (index, row) in rows[..count].iter_mut().enumerate() {
                *row = index as u32 + 1;
            }
            count as c_int
        });
        let expected: Vec<u32> = (1..=total.max(0) as u32).collect();
        assert_eq!((rows, calls.get()), (expected, reads), "{case}");
    }
}
