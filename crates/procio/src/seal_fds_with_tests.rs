// codechi:test zut
mod seal_fds_with {
    use std::ffi::OsString;

    use crate::seal_fds_with::{fd_numbers, ranges_around};

    #[test]
    fn ranges_around_skips_the_kept_fds() {
        for (kept, expected) in [
            (vec![], vec![(3, u32::MAX)]),
            (vec![5, 6], vec![(3, 4), (7, u32::MAX)]),
            (vec![3, 4], vec![(5, u32::MAX)]),
            (vec![3, 9], vec![(4, 8), (10, u32::MAX)]),
        ] {
            assert_eq!(ranges_around(&kept), expected, "kept={kept:?}");
        }
    }

    #[test]
    fn fd_numbers_keeps_only_numeric_nonstandard_descriptors_in_order() {
        for (names, expected) in [
            (vec![".", "..", "0", "1", "2", "3", "17", "abc"], vec![3, 17]),
            (vec!["100", "9", "11", "3"], vec![3, 9, 11, 100]),
            (vec!["-3", "+4", "", " 5", "2147483648"], vec![]),
        ] {
            assert_eq!(fd_numbers(names.iter().map(OsString::from)), expected, "{names:?}");
        }
    }
}
