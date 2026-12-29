// codechi:test zit
use cjin_evaluator::Evaluator;
use cjin_rows::{RowSource, WT};
use std::collections::BTreeSet;

#[test]
fn rows_from_reads_treats_an_ignored_read_as_an_input() {
    let cases = [
        ("ignored read", ".env", true, false, true, true, false),
        ("ignored unread", ".env", true, false, false, false, false),
        ("tracked and ignored", ".env", true, true, true, true, false),
        ("untracked read", ".env", false, false, true, false, true),
        ("ignored build output", "target/gen.txt", true, false, true, false, false),
    ];
    for (case, path, ignored, is_tracked, is_read, has_row, is_untracked) in cases {
        let tmp = tempfile::tempdir().unwrap();
        let top = tmp.path().canonicalize().unwrap();
        let file = top.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "one").unwrap();
        let ignored_paths: BTreeSet<String> = if ignored { [path.to_string()].into() } else { BTreeSet::new() };
        let tracked: BTreeSet<String> = if is_tracked { [path.to_string()].into() } else { BTreeSet::new() };
        let reads = if is_read { [file.clone()].into() } else { BTreeSet::new() };
        let eval = if ignored { Evaluator::new(&top).with_ignored(&ignored_paths) } else { Evaluator::new(&top) };
        let result = eval.rows_from_reads(&reads, &Default::default(), &Default::default(), &tracked, &Default::default());
        let expected_rows = if has_row { vec![(WT, path)] } else { vec![] };
        assert_eq!(result.rows.iter().map(|r| (r.kind.as_str(), r.name.as_str())).collect::<Vec<_>>(), expected_rows, "{case}");
        let expected_untracked = if is_untracked { vec![path] } else { vec![] };
        assert_eq!(result.untracked, expected_untracked, "{case}");

        if case == "ignored read" {
            for (name, bytes) in [("same.txt", "one"), ("different.txt", "two")] {
                std::fs::write(top.join(name), bytes).unwrap();
            }
            let tracked: BTreeSet<String> = ["same.txt".to_string(), "different.txt".to_string()].into();
            let reads = [top.join("same.txt"), top.join("different.txt")].into();
            let reference = Evaluator::new(&top).rows_from_reads(&reads, &Default::default(), &Default::default(), &tracked, &Default::default());
            assert_eq!(reference.rows.len(), 2, "{case}");
            let same = reference.rows.iter().find(|row| row.name == "same.txt").unwrap();
            let different = reference.rows.iter().find(|row| row.name == "different.txt").unwrap();
            let row = &result.rows[0];
            assert_eq!(row.hash, same.hash, "{case}: same bytes");
            assert_ne!(row.hash, different.hash, "{case}: different bytes");
            eval.forget();
            assert_eq!(eval.current(row), row.hash, "{case}: unchanged");
            std::fs::write(&file, "two").unwrap();
            eval.forget();
            assert_ne!(eval.current(row), row.hash, "{case}: changed");
        }
    }
}
