use std::collections::BTreeMap;

use super::ran_on_commit_code;
use crate::receipt::CodePart;

fn code(clean: Option<bool>, before: &str, after: &str) -> CodePart {
    CodePart {
        before: before.into(),
        after: after.into(),
        cover: "whole".into(),
        paths: Vec::new(),
        files: BTreeMap::new(),
        commit: Some("abc123".into()),
        clean,
        sealed: false,
        outside: Vec::new(),
        ..Default::default()
    }
}

#[test]
fn it_needs_the_commits_code_before_and_after_the_run() {
    let rows = [
        ("cleanness unknown, same hash", code(None, "c0de", "c0de"), true),
        ("before differs", code(None, "aaaa", "c0de"), false),
        ("after differs", code(None, "c0de", "bbbb"), false),
        ("clean, hashes differ", code(Some(true), "aaaa", "bbbb"), false),
        ("unclean, same hash", code(Some(false), "c0de", "c0de"), true),
        ("both equal, neither the commit's", code(None, "aaaa", "aaaa"), false),
    ];
    for (case, code, expected) in rows {
        assert_eq!(ran_on_commit_code(&code, "c0de"), expected, "{case}");
    }
}
