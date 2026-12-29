// codechi:test zut

#[test]
fn dep_info() {
    let dir = tempfile::tempdir().unwrap();
    for file in ["build/one-hash/build_script_build-0123.d", "build/two-hash/first.d", "build/two-hash/second.d"] {
        let path = dir.path().join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "").unwrap();
    }
    for (artifact, expected) in [
        ("target/debug/the-program", vec!["target/debug/the-program.d"]),
        ("deps/libfoo-0123456789abcdef.rlib", vec!["deps/libfoo-0123456789abcdef.d", "deps/foo-0123456789abcdef.d"]),
        ("build/one-hash/build-script-build", vec!["build/one-hash/build-script-build.d", "build/one-hash/build_script_build-0123.d"]),
        ("build/two-hash/build-script-build", vec!["build/two-hash/build-script-build.d"]),
    ] {
        let expected: Vec<_> = expected.into_iter().map(|path| dir.path().join(path)).collect();
        assert_eq!(super::dep_info(&dir.path().join(artifact)), expected, "{artifact}");
    }
}
