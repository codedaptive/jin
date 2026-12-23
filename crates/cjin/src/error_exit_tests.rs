// codechi:test zut
use crate::error_exit::error_exit;

#[test]
fn classifies_errors_and_preserves_their_details() {
    let internal = "x\ntool fault: internal; slower path: the tests run by their own tool, without Jin";
    let stopped = cjin_runner::told_to_stop("ccting checkpoint");
    let tagged = format!("4:{stopped}");
    let faulted = format!("4:{stopped}\ntool fault: git; slower path: cjin init once git answers");
    let unsaved = format!("{}\nstore not ready, results not kept: r\ntool fault: store-not-ready; slower path: p", cjin_runner::told_to_stop("x"));
    for (error, allowed, code, message, ended) in [
        ("x", true, 4, internal, false),
        ("3:x", true, 4, internal, false),
        ("1:x", true, 1, "x", false),
        ("1:x", false, 4, internal, false),
        ("4:x\ntool fault: git; slower path: y", false, 4, "x\ntool fault: git; slower path: y", false),
        (&tagged, false, 5, &stopped, true),
        (&faulted, false, 5, &stopped, true),
        (&stopped, true, 5, &stopped, true),
        (&unsaved, false, 4, &unsaved, true),
    ] {
        assert_eq!(error_exit(error, allowed), (code, message.to_owned(), ended), "{error}, allowed={allowed}");
    }
}
