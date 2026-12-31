// codechi:test zut
use crate::{ToolFault, READ_ONLY_REFUSAL};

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
fn listing_incomplete() {
    assert_eq!(
        ToolFault::listing_incomplete(),
        ToolFault::new("listing-incomplete", "The same command once the runner lists its tests whole")
    );
}

#[test]
fn listing_incomplete_at_init() {
    assert_eq!(
        ToolFault::listing_incomplete_at_init(),
        ToolFault::new("listing-incomplete", "The same command once the runner lists its tests whole, or the declarations written by hand")
    );
}

#[test]
fn store_not_ready() {
    assert_eq!(
        ToolFault::store_not_ready(),
        ToolFault::new("store-not-ready", "The same command once the store is ready; if it stays slow, cjin prune first")
    );
}

#[test]
fn read_only_refusal_tag() {
    assert_eq!(READ_ONLY_REFUSAL, "a write reached a store Jin opened read-only and the store refused it");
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
