// codechi:test zut
use crate::ToolFault;

#[test]
fn line() {
    for (reason, path, expected) in [
        ("git", "run git", "tool fault: git; slower path: run git"),
        ("usage", "cjin prove --level zut", "tool fault: usage; slower path: cjin prove --level zut"),
    ] {
        assert_eq!(ToolFault::new(reason, path).line(), expected, "{reason}");
    }
}

#[test]
fn error() {
    for (cause, reason, path, expected) in [
        ("git failed", "git", "run git", "4:git failed\ntool fault: git; slower path: run git"),
        ("bad level", "usage", "cjin prove --level zut", "4:bad level\ntool fault: usage; slower path: cjin prove --level zut"),
    ] {
        assert_eq!(ToolFault::new(reason, path).error(cause), expected, "{cause}");
    }
}

#[test]
fn from_text() {
    for (name, text, expected) in [
        ("last line", "cause\ntool fault: git; slower path: run git", Some(("git", "run git"))),
        ("prefixed", "4:cause\ntool fault: usage; slower path: cjin prove --level zut", Some(("usage", "cjin prove --level zut"))),
        ("prefix on line", "4:tool fault: git; slower path: run git", Some(("git", "run git"))),
        ("missing reason", "tool fault: ; slower path: run git", None),
        ("missing path", "tool fault: git; slower path: ", None),
        ("plain text", "git failed", None),
        ("not last", "tool fault: git; slower path: run git\nmore", None),
    ] {
        let expected = expected.map(|(reason, path)| ToolFault::new(reason, path));
        assert_eq!(ToolFault::from_text(text), expected, "{name}");
    }
}

#[test]
fn cause() {
    for (text, expected) in [
        ("4:first\nsecond\ntool fault: git; slower path: run git", Some("first\nsecond")),
        ("4:git failed\ntool fault: git; slower path: run git", Some("git failed")),
        ("cause\ntool fault: git; slower path: run git", Some("cause")),
        ("4:tool fault: git; slower path: run git", None),
        ("tool fault: git; slower path: run git", None),
    ] {
        assert_eq!(ToolFault::cause(text), expected.map(String::from), "{text}");
    }
}

#[test]
fn internal() {
    assert_eq!(ToolFault::internal(), ToolFault::new("internal", "the tests run by their own tool, without Jin"));
}

#[test]
fn test_file_missing() {
    assert_eq!(
        ToolFault::test_file_missing(),
        ToolFault::new("test-file-missing", "The same command: the next listing drops a deleted file; if it repeats, report it")
    );
}

#[test]
fn no_temp_folder() {
    assert_eq!(crate::NO_TEMP_FOLDER, "no-temp-folder");
    for (name, folder, error, expected_cause, expected_text) in [
        (
            "not a directory", "/var/folders/x/T", "Not a directory",
            "Jin cannot make a scratch home in the temporary folder /var/folders/x/T: Not a directory",
            "4:Jin cannot make a scratch home in the temporary folder /var/folders/x/T: Not a directory\ntool fault: no-temp-folder; slower path: The same command once the temporary folder is one Jin can write",
        ),
        (
            "permission denied", "/tmp", "Permission denied",
            "Jin cannot make a scratch home in the temporary folder /tmp: Permission denied",
            "4:Jin cannot make a scratch home in the temporary folder /tmp: Permission denied\ntool fault: no-temp-folder; slower path: The same command once the temporary folder is one Jin can write",
        ),
    ] {
        let (fault, cause) = ToolFault::no_temp_folder(std::path::Path::new(folder), &std::io::Error::other(error));
        assert_eq!(fault, ToolFault::new("no-temp-folder", "The same command once the temporary folder is one Jin can write"), "{name}");
        assert_eq!(cause, expected_cause, "{name}");
        let text = fault.error(&cause);
        assert_eq!(text, expected_text, "{name}");
        assert_eq!(ToolFault::from_text(&text), Some(fault), "{name}");
        assert_eq!(ToolFault::cause(&text), Some(cause), "{name}");
    }
}

#[test]
fn json() {
    let mut uncovered = ToolFault::new("no-runner", "add roots");
    uncovered.paths.push("a/x.rs".into());
    for (fault, expected) in [
        (ToolFault::new("git", "run git"), serde_json::json!({"reason": "git", "slower_path": "run git"})),
        (uncovered, serde_json::json!({"reason": "no-runner", "slower_path": "add roots", "paths": ["a/x.rs"]})),
    ] {
        assert_eq!(fault.json(), expected, "{}", fault.reason);
    }
}
