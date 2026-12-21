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
fn json() {
    assert_eq!(ToolFault::new("git", "run git").json(), serde_json::json!({"reason": "git", "slower_path": "run git"}));
}
