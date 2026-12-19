#[test]
fn file_of_fault() {
    let internal = "4:missing file\ntool fault: internal; slower path: the tests run by their own tool, without Jin";
    let stop = "4:metadata stopped because Jin was told to stop";
    let bound = "metadata was stopped at the bound --within gave this invocation";
    let timeout = "4:deadline\ntool fault: listing-timeout; slower path: raise the limit";
    for (error, expected) in [
        ("missing file", internal),
        ("4:missing file", internal),
        ("3:missing file", internal),
        (stop, stop),
        (bound, bound),
        (timeout, timeout),
    ] {
        assert_eq!(super::file_of_fault(error.into()), expected, "{error}");
    }
}
