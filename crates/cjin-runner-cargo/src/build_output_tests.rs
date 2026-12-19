// codechi:test zut
use super::build_output;
use std::collections::BTreeSet;
use std::path::Path;

#[test]
fn classifies_build_output_paths() {
    let target = Path::new("/nonexistent-linked-walk/slot/3");
    let top = Path::new("/nonexistent-linked-walk/top");
    let empty = BTreeSet::new();
    let tracked = BTreeSet::from(["src/target/mod.rs".to_string(), "fixtures/target/x.json".to_string()]);
    let nested = Path::new("/nonexistent-linked-walk/target/top");
    for (case, root, path, files, expected) in [
        ("slot", top, target.join("debug/x.d"), &empty, true),
        ("top target", top, top.join("target/debug/x.d"), &tracked, true),
        ("nested target", top, top.join("crates/a/target/debug/x"), &empty, true),
        ("tracked source", top, top.join("src/target/mod.rs"), &tracked, false),
        ("tracked fixture", top, top.join("fixtures/target/x.json"), &tracked, false),
        ("untracked sibling", top, top.join("src/target/x.rs"), &tracked, true),
        ("swift build", top, top.join(".build/x"), &tracked, true),
        ("source", top, top.join("src/lib.rs"), &empty, false),
        ("targets filename", top, top.join("src/targets.rs"), &empty, false),
        ("target filename", top, top.join("src/target.rs"), &empty, false),
        ("old target", top, "/nonexistent-linked-walk/old/target/debug/deps/libx.rlib".into(), &empty, true),
        ("toolchain", top, "/home/u/.rustup/toolchains/x/lib/rustlib/aarch64-apple-darwin/lib/libstd.rlib".into(), &empty, false),
        ("target above top", nested, nested.join("src/lib.rs"), &empty, false),
    ] {
        assert_eq!(build_output(&path, root, target, files), expected, "{case}");
    }
}
