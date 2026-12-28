// codechi:test zut
use cjin_rows::{Row, DECL, STAT, WT};
use std::collections::BTreeSet;

#[test]
fn pinned_row() {
    let cases = [
        ("tracked lock", WT, "Cargo.lock", "hash", true, true),
        ("untracked lock", WT, "Cargo.lock", "hash", false, false),
        ("tracked nested toolchain", STAT, "sub/rust-toolchain.toml", "hash", true, true),
        ("untracked compiler version", DECL, "version:rustc -vV", "hash", false, true),
        ("tracked source", WT, "src/a.rs", "hash", true, false),
        ("tracked lock with an unreadable stored hash", WT, "Cargo.lock", cjin_rows::UNREADABLE, true, false),
        ("tracked lock never checked", WT, "Cargo.lock", cjin_rows::UNCHECKED, true, false),
    ];
    let mut failures = Vec::new();
    for (case, kind, name, hash, is_tracked, expected) in cases {
        let row = Row { kind: kind.into(), name: name.into(), hash: hash.into() };
        let tracked: BTreeSet<String> = if is_tracked { [name.to_owned()].into() } else { BTreeSet::new() };
        let actual = super::pinned_row(&row, &tracked);
        if actual != expected { failures.push(format!("{case}: got {actual}, expected {expected}")); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
