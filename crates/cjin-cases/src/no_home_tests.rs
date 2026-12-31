// codechi:test zut
#[cfg(not(windows))]
#[test]
fn no_home() {
    use crate::ToolFault;

    for (entry, expected_cause, expected_text) in [
        (
            "~/x",
            "Jin was started with no home folder, so the declared outside path ~/x cannot be resolved",
            "4:Jin was started with no home folder, so the declared outside path ~/x cannot be resolved\ntool fault: no-home; slower path: HOME set to your home folder, or the path written as an absolute path, then the same command",
        ),
        (
            "~/a/b",
            "Jin was started with no home folder, so the declared outside path ~/a/b cannot be resolved",
            "4:Jin was started with no home folder, so the declared outside path ~/a/b cannot be resolved\ntool fault: no-home; slower path: HOME set to your home folder, or the path written as an absolute path, then the same command",
        ),
    ] {
        let (fault, cause) = ToolFault::no_home(entry);
        assert_eq!(fault, ToolFault::new("no-home", "HOME set to your home folder, or the path written as an absolute path, then the same command"), "{entry}");
        assert_eq!(cause, expected_cause, "{entry}");
        let text = fault.error(&cause);
        assert_eq!(text, expected_text, "{entry}");
        assert_eq!(ToolFault::from_text(&text), Some(fault), "{entry}");
        assert_eq!(ToolFault::cause(&text), Some(cause), "{entry}");
    }
}
