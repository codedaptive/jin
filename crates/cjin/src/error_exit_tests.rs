use crate::error_exit::error_exit;

#[test]
fn classifies_errors_and_preserves_their_details() {
    let internal = "x\ntool fault: internal; slower path: the tests run by their own tool, without Jin";
    let stopped = cjin_runner::told_to_stop("ccting checkpoint");
    let tagged = format!("4:{stopped}");
    let git = format!("{stopped}\ntool fault: git; slower path: cjin init once git answers");
    let faulted = format!("4:{git}");
    let store = format!("store not ready, results not kept: the store is locked\n{stopped}\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, ccjin prune first");
    let unsaved = format!("4:{store}");
    for (error, allowed, code, message, ended) in [
        ("x", true, 4, internal, false),
        ("3:x", true, 4, internal, false),
        ("1:x", true, 1, "x", false),
        ("1:x", false, 4, internal, false),
        ("4:x\ntool fault: git; slower path: y", false, 4, "x\ntool fault: git; slower path: y", false),
        (&tagged, false, 5, &stopped, true),
        (&faulted, false, 4, &git, true),
        (&unsaved, false, 4, &store, true),
        (&stopped, true, 5, &stopped, true),
    ] {
        assert_eq!(error_exit(error, allowed), (code, message.to_owned(), ended), "{error}, allowed={allowed}");
    }
}
