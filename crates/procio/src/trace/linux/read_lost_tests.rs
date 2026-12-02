use std::io::{Error, ErrorKind};

use crate::trace::linux::read_lost::read_lost;

#[test]
fn read_lost_is_false_only_when_the_tracee_or_descriptor_is_gone() {
    let cases: [(&str, Error, bool); 5] = [
        ("ESRCH", Error::from_raw_os_error(3), false),
        ("ENOENT", Error::from_raw_os_error(2), false),
        ("EIO", Error::from_raw_os_error(5), true),
        ("EACCES", Error::from_raw_os_error(13), true),
        ("short read", Error::new(ErrorKind::UnexpectedEof, "short"), true),
    ];
    for (name, error, expected) in cases {
        assert_eq!(read_lost(&error), expected, "{name}");
    }
}
