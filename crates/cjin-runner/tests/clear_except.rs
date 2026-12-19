// codechi:test zit
use cjin_runner::{clear_except, FILLING};
use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;

#[test]
fn clear_except_clears_unkept_entries_and_marker() {
    for (row, keep, marked, error) in [
        ("lock survives", vec![".cjin-lock"], true, None),
        ("several names survive", vec![".cjin-lock", "first", "second"], true, None),
        ("missing marker", vec![".cjin-lock"], false, Some(ErrorKind::NotFound)),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path();
        for name in &keep {
            fs::write(path.join(name), "kept").unwrap();
        }
        fs::write(path.join("stray"), "discard").unwrap();
        fs::create_dir(path.join("stray-dir")).unwrap();
        fs::write(path.join("stray-dir/inside"), "discard").unwrap();
        if marked {
            fs::write(path.join(FILLING), "").unwrap();
        }

        let result = clear_except(path, &keep);
        assert_eq!(result.err().map(|e| e.kind()), error, "{row}");
        let remaining: BTreeSet<_> = fs::read_dir(path)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        let expected: BTreeSet<_> = keep.iter().map(|name| name.to_string()).collect();
        assert_eq!(remaining, expected, "{row}");
    }
}
