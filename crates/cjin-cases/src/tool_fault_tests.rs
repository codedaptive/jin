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
fn lines() {
    let mut git = ToolFault::new("git", "s");
    git.commands = vec!["git status".into(), "git log".into()];
    git.paths = vec!["b".into(), "a".into()];
    assert_eq!(git.lines(), ["command: git status", "command: git log", "path: b", "path: a", "tool fault: git; slower path: s"]);
}

#[test]
fn error() {
    let mut git = ToolFault::new("git", "the same command once git answers");
    git.commands.push("git rev-parse --verify HEAD".into());
    git.paths.push("jin.toml".into());
    for (cause, fault, expected) in [
        ("git failed", ToolFault::new("git", "run git"), "4:git failed\ntool fault: git; slower path: run git"),
        ("bad level", ToolFault::new("usage", "cjin prove --level zut"), "4:bad level\ntool fault: usage; slower path: cjin prove --level zut"),
        ("could not read\npath: jin.toml", ToolFault::new("git", "s"),
         "4:could not read\n path: jin.toml\ntool fault: git; slower path: s"),
        ("could not run\ncommand: git status", ToolFault::new("git", "s"),
         "4:could not run\n command: git status\ntool fault: git; slower path: s"),
        ("command: git status\npath: jin.toml", git.clone(),
         concat!("4: command: git status\n path: jin.toml\ncommand: git rev-parse --verify HEAD\npath: jin.toml\n",
                 "tool fault: git; slower path: the same command once git answers")),
        ("cause", git, concat!("4:cause\ncommand: git rev-parse --verify HEAD\npath: jin.toml\n",
                               "tool fault: git; slower path: the same command once git answers")),
        ("cause", ToolFault::new("git", "s"), "4:cause\ntool fault: git; slower path: s"),
    ] {
        let text = fault.error(cause);
        assert_eq!(text, expected, "{cause}");
        assert_eq!(ToolFault::from_text(&text), Some(fault), "{cause}");
    }
}

#[test]
fn from_text() {
    for (paths, commands) in [
        (vec!["a", "b"], vec![]),
        (vec![], vec!["git status", "git log"]),
        (vec!["jin.toml"], vec!["git status"]),
        (vec![], vec![]),
    ] {
        let mut fault = ToolFault::new("git", "s");
        fault.paths = paths.into_iter().map(String::from).collect();
        fault.commands = commands.into_iter().map(String::from).collect();
        for cause in ["cause", "could not read\npath: jin.toml", "could not run\ncommand: git status"] {
            assert_eq!(ToolFault::from_text(&fault.error(cause)).as_ref(), Some(&fault), "{cause}");
        }
    }
    let mut separated = ToolFault::new("git", "s");
    separated.paths.push("a".into());
    assert_eq!(ToolFault::from_text("4:command: x\nplain cause line\npath: a\ntool fault: git; slower path: s"), Some(separated));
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
