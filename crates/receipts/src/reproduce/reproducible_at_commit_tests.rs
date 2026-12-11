use std::collections::BTreeMap;

use super::reproducible_at_commit;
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
fn it_needs_a_clean_folder_or_the_commits_code_to_have_run() {
    let rows = [
        ("clean, hashes differ", code(Some(true), "aaaa", "bbbb"), true),
        ("unclean, same hash", code(Some(false), "c0de", "c0de"), true),
        ("unclean, before differs", code(Some(false), "aaaa", "c0de"), false),
        ("unclean, after differs (moved)", code(Some(false), "c0de", "bbbb"), false),
        ("cleanness unknown, same hash", code(None, "c0de", "c0de"), true),
        ("cleanness unknown, differs", code(None, "aaaa", "aaaa"), false),
    ];
    for (case, code, reproducible) in rows {
        assert_eq!(reproducible_at_commit(&code, "c0de"), reproducible, "{case}");
    }
}
