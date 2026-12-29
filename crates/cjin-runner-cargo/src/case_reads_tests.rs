// codechi:test zit
use std::collections::{BTreeMap, BTreeSet};

use crate::case_reads::case_reads;

#[test]
fn case_reads_matches_labels_and_preserves_name_order() {
    let top = std::env::temp_dir().join("case_reads_contract_top");
    let named: BTreeMap<_, BTreeSet<_>> = [
        ("abcdefghijklmn", vec![top.join("src").join("fourteen.rs")]),
        ("abcdefghijklmé", vec![top.join("src").join("accented.rs")]),
        ("abcdefghijklmno", vec![top.join("src").join("prefix.rs")]),
        ("abcdefghijklmno_case", vec![top.join("src").join("exact.rs")]),
        ("exact", vec![top.join("src").join("one.rs"), std::env::temp_dir().join("case_reads_outside.rs")]),
        ("short", vec![top.join("src").join("short.rs")]),
    ].into_iter().map(|(label, paths)| (label.to_owned(), paths.into_iter().collect())).collect();
    let cases: &[(&str, &[&str], &[&[&str]])] = &[
        ("exact", &["exact"], &[&["src/one.rs"]]),
        ("14-byte prefix does not match", &["abcdefghijklmn_case"], &[&[]]),
        ("14-character 15-byte prefix matches", &["abcdefghijklmé_case"], &[&["src/accented.rs"]]),
        ("15-byte prefix and exact union", &["abcdefghijklmno_case"], &[&["src/exact.rs", "src/prefix.rs"]]),
        ("short prefix does not match", &["short_case"], &[&[]]),
        ("no matching label", &["missing"], &[&[]]),
        ("name order", &["missing", "exact", "abcdefghijklmno_case"], &[&[], &["src/one.rs"], &["src/exact.rs", "src/prefix.rs"]]),
    ];
    let mut failures = Vec::new();
    for (label, names, expected) in cases {
        let expected: Vec<BTreeSet<String>> = expected.iter().map(|paths| paths.iter().map(|path| (*path).to_owned()).collect()).collect();
        let actual = case_reads(&named, names, &top, &mut BTreeSet::new(), &mut BTreeSet::new(), &mut BTreeMap::new()).unwrap();
        if actual != expected {
            failures.push(format!("{label}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[cfg(unix)]
#[test]
fn case_reads_keeps_an_unresolved_named_read() {
    let temp = tempfile::tempdir().unwrap();
    let top = temp.path().canonicalize().unwrap();
    std::os::unix::fs::symlink("loop", top.join("loop")).unwrap();
    let named = BTreeMap::from([("case_one".to_owned(), BTreeSet::from([top.join("loop/child")]))]);
    let mut reads = BTreeSet::new();
    let mut failed_reads = BTreeSet::new();
    let actual = case_reads(&named, &["case_one"], &top, &mut reads, &mut failed_reads, &mut BTreeMap::new());
    assert!(actual.is_ok(), "unresolved named read must be kept: {actual:?}");
    assert_eq!(actual.unwrap(), vec![BTreeSet::from(["loop/child".to_owned()])]);
    let expected = BTreeSet::from([top.join("loop/child")]);
    assert_eq!(failed_reads, expected);
    assert_eq!(reads, expected);
}

#[cfg(unix)]
#[test]
fn case_reads_resolves_a_symlinked_top() {
    let temp = tempfile::tempdir().unwrap();
    let real = temp.path().join("real");
    std::fs::create_dir(&real).unwrap();
    let link = temp.path().join("link");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let canonical = crate::cargo_path(&real, plain_path::canonical).unwrap();
    let named: BTreeMap<_, BTreeSet<_>> = [(
        "case_one".to_owned(),
        [canonical.join("src").join("a.rs"), canonical.join("b.rs")].into_iter().collect(),
    )].into_iter().collect();
    let expected: Vec<BTreeSet<String>> = vec![["b.rs".to_owned(), "src/a.rs".to_owned()].into_iter().collect()];
    assert_eq!(case_reads(
        &named, &["case_one"], &link, &mut BTreeSet::new(), &mut BTreeSet::new(), &mut BTreeMap::new(),
    ).unwrap(), expected);
}
