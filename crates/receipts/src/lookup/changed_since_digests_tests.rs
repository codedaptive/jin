use std::collections::BTreeMap;

use crate::cover::{entry_digest, file_digests, CoverEntry, CoverRules, EntryContent};
use crate::receipt::Verdict;
use super::{changed_since, changed_since_digests, fixture_receipt, ChangeKind, FileChange};

fn file(path: &str, bytes: &[u8], executable: bool) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::file(executable, bytes.to_vec()) }
}

struct Case {
    name: &'static str,
    then: Vec<CoverEntry>,
    now: Vec<CoverEntry>,
    expected: Vec<FileChange>,
}

#[test]
fn digest_maps_name_the_same_changes_as_entries() {
    let rules = CoverRules { ignore: vec!["*.log".into()], also: vec![] };
    let cases = [
        Case {
            name: "added removed modified and ignored",
            then: vec![file("src/b", b"b", false), file("src/d", b"old", false)],
            now: vec![
                file("src/d", b"new", false), file("src/a", b"a", false),
                file("build/out.log", b"ignored", false), file("jin.toml", b"config", false),
                file("validation/jin/unit/x.json", b"receipt", false), file(".jin/index", b"index", false),
            ],
            expected: vec![
                FileChange { path: "src/a".into(), change: ChangeKind::Added },
                FileChange { path: "src/b".into(), change: ChangeKind::Removed },
                FileChange { path: "src/d".into(), change: ChangeKind::Modified },
            ],
        },
        Case {
            name: "executable flip",
            then: vec![file("run.sh", b"run", false)],
            now: vec![file("run.sh", b"run", true)],
            expected: vec![FileChange { path: "run.sh".into(), change: ChangeKind::Modified }],
        },
        Case {
            name: "unchanged",
            then: vec![file("src/a", b"a", false)],
            now: vec![file("src/a", b"a", false), file("out.log", b"ignored", false)],
            expected: vec![],
        },
    ];
    for case in cases {
        let mut receipt = fixture_receipt("a1", "linux-x86_64", 10, Verdict::Proven);
        receipt.code.files = file_digests(&case.then, &rules);
        let all: BTreeMap<_, _> = case.now.iter().map(|entry| (entry.path.clone(), entry_digest(entry))).collect();
        let filtered = file_digests(&case.now, &rules);
        assert_eq!(changed_since(&receipt, &case.now, &rules), case.expected, "{} entries", case.name);
        for (label, digests) in [("filtered", filtered), ("unfiltered", all)] {
            assert_eq!(changed_since_digests(&receipt, &digests, &rules), case.expected, "{} {label}", case.name);
        }
    }
}
