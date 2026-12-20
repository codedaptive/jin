use crate::error_exit::error_exit;

#[test]
fn exit_ranking_classifies_errors_and_preserves_their_details() {
    let internal = "x\ntool fault: internal; slower path: the tests run by their own tool, without Jin";
    let stopped = cjin_runner::told_to_stop("ccting checkpoint");
    let tagged = format!("4:{stopped}");
    let fault_message = format!("{stopped}\ntool fault: git; slower path: cjin init once git answers");
    let faulted = format!("4:{fault_message}");
    let bound = cjin_runner::stopped_text("cargo metadata", std::time::Duration::ZERO, true, "build");
    let tagged_bound = format!("4:{bound}");
    let bound_fault = format!("{bound}\ntool fault: git; slower path: y");
    let finding_bound = format!("1:{bound}");
    for (error, allowed, code, message, ended) in [
        ("x", true, 4, internal, false),
        ("3:x", true, 4, internal, false),
        ("1:x", true, 1, "x", false),
        ("1:x", false, 4, internal, false),
        ("4:x\ntool fault: git; slower path: y", false, 4, "x\ntool fault: git; slower path: y", false),
        (&tagged, false, 5, &stopped, true),
        (&faulted, false, 4, &fault_message, true),
        (&stopped, true, 5, &stopped, true),
        (&bound, true, 5, &bound, false),
        (&tagged_bound, false, 5, &bound, false),
        (&bound_fault, false, 4, &bound_fault, false),
        (&finding_bound, true, 1, &bound, false),
    ] {
        assert_eq!(error_exit(error, allowed), (code, message.to_owned(), ended), "{error}, allowed={allowed}");
    }
}
