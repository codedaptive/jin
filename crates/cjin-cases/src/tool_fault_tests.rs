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
    let mut git = ToolFault::new("git", "the same command once git answers");
    git.commands = vec!["git status --porcelain".into(), "git rev-parse HEAD".into()];
    for (cause, fault, expected) in [
        ("git failed", ToolFault::new("git", "run git"), "4:git failed\ntool fault: git; slower path: run git"),
        ("bad level", ToolFault::new("usage", "cjin prove --level zut"), "4:bad level\ntool fault: usage; slower path: cjin prove --level zut"),
        ("cause", git, "4:cause\ncommand: git status --porcelain\ncommand: git rev-parse HEAD\ntool fault: git; slower path: the same command once git answers"),
    ] {
        let text = fault.error(cause);
        assert_eq!(text, expected, "{cause}");
        assert_eq!(ToolFault::from_text(&text), Some(fault), "{cause}");
    }
}

#[test]
fn from_text() {
    for (name, text, expected) in [
        ("no adjacent commands", "command: ignored\ncause\ntool fault: git; slower path: run git", Some(("git", "run git"))),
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
fn internal() {
    assert_eq!(ToolFault::internal(), ToolFault::new("internal", "the tests run by their own tool, without Jin"));
}

#[test]
fn json() {
    let mut uncovered = ToolFault::new("no-runner", "add roots");
    uncovered.paths.push("a/x.rs".into());
    let mut git = ToolFault::new("git", "the same command once git answers");
    git.commands = vec!["git status --porcelain".into(), "git rev-parse HEAD".into()];
    for (fault, expected) in [
        (git, serde_json::json!({"reason": "git", "slower_path": "the same command once git answers",
                                "commands": ["git status --porcelain", "git rev-parse HEAD"]})),
        (ToolFault::new("git", "run git"), serde_json::json!({"reason": "git", "slower_path": "run git"})),
        (uncovered, serde_json::json!({"reason": "no-runner", "slower_path": "add roots", "paths": ["a/x.rs"]})),
    ] {
        assert_eq!(fault.json(), expected, "{}", fault.reason);
    }
}
