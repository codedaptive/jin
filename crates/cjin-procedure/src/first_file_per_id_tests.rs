use crate::cases::{FileKind, Listed};
use crate::first_file_per_id::first_file_per_id;
use cjin_cases::{RunnerConfig, TestCase};
use std::collections::BTreeMap;

#[test]
fn keeps_the_first_file_for_each_case_id() {
    let runner = RunnerConfig { name: "rs".into(), kind: "cargo".into(), roots: vec![], program: None };
    let listed = |id: &str, file: &str| Listed {
        case: TestCase::parse(id, &runner).unwrap(),
        file: file.into(),
        kind: FileKind::Declared,
        holder: None,
    };
    for (entries, expected) in [
        (
            [listed("rs:a/unit/a::one", "z.rs"), listed("rs:a/unit/a::one", "a.rs")],
            BTreeMap::from([("rs:a/unit/a::one", "z.rs")]),
        ),
        (
            [listed("rs:a/unit/a::one", "z.rs"), listed("rs:a/unit/a::two", "a.rs")],
            BTreeMap::from([("rs:a/unit/a::one", "z.rs"), ("rs:a/unit/a::two", "a.rs")]),
        ),
    ] {
        assert_eq!(first_file_per_id(&entries), expected);
    }
}
