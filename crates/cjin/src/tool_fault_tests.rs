use super::tool_fault::tool_fault;

#[test]
fn faults_name_the_cause_and_the_slower_path() {
    for (reason, path, cause, expected) in [
        ("git", "the same command with --base <revision>", "no merge-base",
         "4:no merge-base\ntool fault: git; slower path: the same command with --base <revision>"),
    ] {
        assert_eq!(tool_fault(reason, path, cause), expected);
    }
}
