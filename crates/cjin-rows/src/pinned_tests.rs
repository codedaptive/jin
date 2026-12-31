// codechi:test zut
use super::*;
use crate::{DECL, ENV, LIST, OUT, PROGRAM, STAT, WT};

#[test]
fn pinned_depends_on_tracked_lock_files() {
    let tracked = BTreeSet::from([
        "sample/Cargo.lock".to_string(),
        "pkg/Package.resolved".to_string(),
        "rust-toolchain".to_string(),
        "tools/rust-toolchain.toml".to_string(),
        "src/lib.rs".to_string(),
    ]);
    let cases = [
        (WT, "sample/Cargo.lock", true),
        (STAT, "sample/Cargo.lock", true),
        (WT, "pkg/Package.resolved", true),
        (STAT, "rust-toolchain", true),
        (WT, "tools/rust-toolchain.toml", true),
        (WT, "sample/Package.resolved", false),
        (STAT, "rust-toolchain.toml", false),
        (WT, "Cargo.lock", false),
        (STAT, "other/rust-toolchain", false),
        (WT, "src/lib.rs", false),
        (STAT, "src/lib.rs", false),
        (PROGRAM, "/bin/rustc", true),
        (DECL, "version:rustc", true),
        (ENV, "RUSTFLAGS", false),
        (LIST, "sample/Cargo.lock", false),
        (OUT, "sample/Cargo.lock", false),
    ];
    let failures: Vec<_> = cases.into_iter().filter_map(|(kind, name, expected)| {
        let actual = pinned(&Row::new(kind, name, "hash"), &tracked);
        (actual != expected).then_some((kind, name, expected, actual))
    }).collect();
    assert!(failures.is_empty(), "pinned mismatches (kind, name, expected, actual): {failures:?}");
}
