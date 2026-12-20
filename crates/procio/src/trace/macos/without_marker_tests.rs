use super::without_marker::without_marker;
use std::ptr::null;

#[test]
fn removes_only_argument_markers() {
    let a = c"A=one".as_ptr();
    let b = c"JIN_ARGUMENTS_ONLY_EXTRA=x".as_ptr();
    let first = c"JIN_ARGUMENTS_ONLY=1".as_ptr();
    let second = c"JIN_ARGUMENTS_ONLY=0".as_ptr();
    for (input, expected) in [
        (vec![a, first, b, second, null()], vec![a, b, null()]),
        (vec![b, a, null()], vec![b, a, null()]),
        (vec![null()], vec![null()]),
    ] {
        // SAFETY: each row ends in null and all entries before it point to static C strings.
        assert_eq!(unsafe { without_marker(input.as_ptr()) }, expected);
    }
}
