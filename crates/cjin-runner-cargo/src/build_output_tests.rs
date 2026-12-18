// codechi:test zut
use super::build_output;
use std::path::Path;

#[test]
fn classifies_build_output_paths() {
    let target = Path::new("/nonexistent-linked-walk/slot/3");
    for (case, top, path, expected) in [
        ("slot", "/nonexistent-linked-walk/top", "/nonexistent-linked-walk/slot/3/debug/x.d", true),
        ("top target", "/nonexistent-linked-walk/top", "/nonexistent-linked-walk/top/target/debug/x.d", true),
        ("nested target", "/nonexistent-linked-walk/top", "/nonexistent-linked-walk/top/crates/a/target/debug/x", true),
        ("source", "/nonexistent-linked-walk/top", "/nonexistent-linked-walk/top/src/lib.rs", false),
        ("targets filename", "/nonexistent-linked-walk/top", "/nonexistent-linked-walk/top/src/targets.rs", false),
        ("target filename", "/nonexistent-linked-walk/top", "/nonexistent-linked-walk/top/src/target.rs", false),
        ("old target", "/nonexistent-linked-walk/top", "/nonexistent-linked-walk/old/target/debug/deps/libx.rlib", true),
        ("toolchain", "/nonexistent-linked-walk/top", "/home/u/.rustup/toolchains/x/lib/rustlib/aarch64-apple-darwin/lib/libstd.rlib", false),
        ("target above top", "/nonexistent-linked-walk/target/top", "/nonexistent-linked-walk/target/top/src/lib.rs", false),
    ] {
        assert_eq!(build_output(Path::new(path), Path::new(top), target), expected, "{case}");
    }
}
