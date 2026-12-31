// codechi:test zut
use super::listed_files::listed_files;
use cjin_cases::{TestCase, TestKind};
use cjin_runner::RunFault;
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn listed_files_collects_kept_cases() {
    let mut failed = Vec::new();
    for (label, cases, known, files, unplaced, held, error) in [
        ("two in one file", vec![("a", "test", "tests/a.rs", false), ("b", "test", "tests/a.rs", false)], vec![], vec!["tests/a.rs"], vec![], vec![("tests/a.rs", vec!["a", "b"])], None),
        ("doc held only", vec![("a", "doc", "tests/a.rs", false)], vec![], vec![], vec![], vec![("tests/a.rs", vec!["a"])], None),
        ("unknown unit held only", vec![("a", "unit", "src/lib.rs", false)], vec![], vec![], vec![], vec![("src/lib.rs", vec!["a"])], None),
        ("known unit kept", vec![("a", "unit", "src/lib.rs", false)], vec!["src/lib.rs"], vec!["src/lib.rs"], vec![], vec![("src/lib.rs", vec!["a"])], None),
        ("module unit kept", vec![("a", "unit", "src/lib.rs", true)], vec![], vec!["src/lib.rs"], vec![], vec![("src/lib.rs", vec!["a"])], None),
        ("unknown bin held only", vec![("a", "bin", "src/main.rs", false)], vec![], vec![], vec![], vec![("src/main.rs", vec!["a"])], None),
        ("folder retained", vec![("a", "test", "tests/", false)], vec![], vec!["tests/"], vec![("tests/", vec![("a", Some("tests/a.rs"))])], vec![("tests/", vec!["a"])], None),
        ("unconfigured skipped", vec![("a", "test", "unconfigured", false)], vec![], vec![], vec![], vec![], None),
        ("file error", vec![("a", "test", "error", false)], vec![], vec![], vec![], vec![], Some("file error")),
    ] {
        let row = std::panic::catch_unwind(|| {
            let inputs: Vec<TestCase> = cases.iter().map(|(id, kind, _, _)| TestCase {
                id: (*id).into(), runner: "cargo".into(),
                kind: TestKind::Cargo { root: ".".into(), kind: (*kind).into(), target: "target".into(), name: (*id).into() },
            }).collect();
            let known: BTreeSet<String> = known.into_iter().map(String::from).collect();
            let file_of = |case: &TestCase| {
                let (_, _, file, module) = cases.iter().find(|(id, _, _, _)| *id == case.id).unwrap();
                match *file {
                    "unconfigured" => None,
                    "error" => Some(Err(RunFault::Failed("file error".into()))),
                    file => Some(Ok((file.into(), *module))),
                }
            };
            let holder_of = |_: &TestCase| Some("tests/a.rs".into());
            let expected = match error {
                Some(error) => Err(RunFault::Failed(error.into())),
                None => Ok((
                    files.into_iter().map(String::from).collect(),
                    unplaced.into_iter().map(|(path, ids)| (path.into(), ids.into_iter().map(|(id, holder)| (id.into(), holder.map(String::from))).collect())).collect(),
                    held.into_iter().map(|(path, ids)| (path.into(), ids.into_iter().map(String::from).collect())).collect::<BTreeMap<_, BTreeSet<_>>>(),
                )),
            };
            assert_eq!(listed_files(inputs, &known, &file_of, &holder_of), expected, "{label}");
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
