// codechi:test zut
use super::*;

#[test]
fn is_build_output_classifies_paths_with_tracked_precedence() {
    let cases = [
        ("target/model.bin", true, false),
        ("target/debug/x", false, true),
        ("crates/a/target/debug/x", false, true),
        ("crates/a/target/fixture.txt", true, false),
        (".build/debug/x", false, true),
        ("Pkg/.swiftpm/config", false, true),
        ("Pkg/.build/keep.txt", true, false),
        (".git/HEAD", false, true),
        (".jj/repo", false, true),
        (".jin/x", false, true),
        ("src/main.rs", false, false),
        ("targets/x", false, false),
        ("src/target.rs", false, false),
        (".git/HEAD", true, false),
        (".jj/repo", true, false),
        (".jin/x", true, false),
        ("Pkg/.swiftpm/config", true, false),
        ("target", false, true),
        ("src/target", false, false),
        ("src/.build", false, true),
        ("src/.swiftpm", false, true),
        ("src/.git/HEAD", false, false),
        ("src/.jj/repo", false, false),
        ("src/.jin/x", false, false),
        ("src/.build-cache/x", false, false),
        ("src/.swiftpm-cache/x", false, false),
    ];
    for (rel, is_tracked, expected) in cases {
        let tracked: BTreeSet<String> = if is_tracked { [rel.to_string()].into() } else { BTreeSet::new() };
        assert_eq!(is_build_output(rel, &tracked), expected, "rel={rel:?}, tracked={is_tracked}");
    }
}
