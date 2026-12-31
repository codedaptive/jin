// codechi:test zut
use crate::left_out_fault::left_out_fault;

#[test]
fn left_out_fault_cases() {
    assert_eq!(left_out_fault(Default::default()), None);
    for (names, paths, line) in [
        (
            vec!["py:a/v2"],
            vec!["py:a/v2"],
            "tool fault: left-out; slower path: prove in a folder that holds it: py:a/v2",
        ),
        (
            vec!["py:a/v2", "z/data", "a/file", "z/data"],
            vec!["a/file", "py:a/v2", "z/data"],
            "tool fault: left-out; slower path: prove in a folder that holds it: a/file, py:a/v2, z/data",
        ),
    ] {
        let fault = left_out_fault(names.into_iter().map(String::from).collect()).unwrap();
        assert_eq!(fault.paths, paths);
        assert_eq!(fault.line(), line);
    }
}
