use super::test_file_unread::test_file_unread;
use std::path::{Path, PathBuf};

#[test]
fn a_traced_root_without_its_test_file_read_gives_the_fault_line() {
    let one = &["py:tests/test_a.py::test_one".to_owned()][..];
    let two = &["py:tests/test_a.py::one".to_owned(), "py:tests/test_a.py::two".to_owned()][..];
    let fault = Some("py:tests/test_a.py::test_one: the tracer recorded no read of its test file /repo/tests/test_a.py, a tracer fault (inputs not known): results cover every tracked file");
    let batch = Some("py:tests/test_a.py::one, py:tests/test_a.py::two: the tracer recorded no read of its test file /repo/tests/test_a.py, a tracer fault (inputs not known): results cover every tracked file");
    for (row, ids, parents, paths, expected) in [
        ("root traced, test file read", one, &[7][..], &["/repo/tests/test_a.py", "/repo/data.txt"][..], None),
        ("root traced, only data read", one, &[7], &["/repo/data.txt"], fault),
        ("root traced, nothing read", one, &[7], &[], fault),
        ("root traced, a child it started also traced", one, &[7, 40], &["/repo/data.txt"], fault),
        ("root unseen, a traced child of it", one, &[40], &[], None),
        ("untraced: no process recorded", one, &[], &[], None),
        ("two cases of one file", two, &[7], &[], batch),
    ] {
        let reads = paths.iter().map(PathBuf::from).collect();
        assert_eq!(
            test_file_unread(Path::new("/repo"), "tests/test_a.py", ids, 7, parents.iter().copied(), &reads).as_deref(),
            expected, "{row}"
        );
    }
}
