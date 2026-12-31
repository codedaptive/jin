// codechi:test zut
use super::RootReads;
use cjin_rows::Row;
use std::cell::Cell;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

#[test]
fn add_classifies_and_deduplicates_reads() {
    let top = Path::new("/nonexistent-linked-walk/top");
    let target = Path::new("/nonexistent-linked-walk/build-slot/7");
    let root = Path::new("/nonexistent-linked-walk/target/pkg/src/lib.rs");
    let tracked = BTreeSet::new();
    let roots = BTreeSet::from([root.to_path_buf()]);
    let cases = [
        ("old target", "/nonexistent-linked-walk/old/target/debug/deps/libx.rlib", "/nonexistent-linked-walk/old/target/debug/deps/libx.rlib", 1, false, 1),
        ("build slot", "/nonexistent-linked-walk/build-slot/7/debug/deps/x.rlib", "/nonexistent-linked-walk/build-slot/7/debug/deps/x.rlib", 1, false, 1),
        ("root in target", "/nonexistent-linked-walk/target/pkg/src/lib.rs", "/nonexistent-linked-walk/target/pkg/src/lib.rs", 1, true, 1),
        ("alias", "src/alias.rs", "/nonexistent-linked-walk/target/pkg/src/lib.rs", 1, true, 2),
        ("repeated alias", "src/alias.rs", "/nonexistent-linked-walk/target/pkg/src/lib.rs", 2, true, 2),
    ];
    for (case, name, queried, adds, contained, calls) in cases {
        let count = Cell::new(0);
        let resolve = |path: &Path| -> PathBuf {
            count.set(count.get() + 1);
            if path == Path::new("/nonexistent-linked-walk/top/src/alias.rs") {
                root.to_path_buf()
            } else {
                path.to_path_buf()
            }
        };
        let read = |path: &Path| Ok(resolve(path));
        let mut reads = RootReads::new(top, resolve(top), target, &roots, &tracked, &read);
        for _ in 0..adds {
            reads.add(&[Row::new("wt", name, "hash")]).unwrap();
        }
        assert_eq!(reads.contains(Path::new(queried)), contained, "{case}");
        assert_eq!(count.get(), calls, "{case}");
    }
}

#[test]
fn add_relative_root_under_aliased_top() {
    let top = Path::new("/nonexistent-linked-walk/alias/top");
    let target = Path::new("/nonexistent-linked-walk/slot/3");
    let root = Path::new("/nonexistent-linked-walk/real/top/services/target/lib/src/lib.rs");
    let tracked = BTreeSet::new();
    let roots = BTreeSet::from([root.to_path_buf()]);
    let count = Cell::new(0);
    let resolve = |path: &Path| -> PathBuf {
        count.set(count.get() + 1);
        if path == Path::new("/nonexistent-linked-walk/alias/top") {
            PathBuf::from("/nonexistent-linked-walk/real/top")
        } else {
            path.to_path_buf()
        }
    };
    let read = |path: &Path| Ok(resolve(path));
    let mut reads = RootReads::new(top, resolve(top), target, &roots, &tracked, &read);
    reads.add(&[Row::new("wt", "services/target/lib/src/lib.rs", "hash")]).unwrap();
    assert!(reads.contains(root));
    assert_eq!(count.get(), 1);
}
