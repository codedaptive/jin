// codechi:test rit
#[cfg(unix)]
#[test]
fn keg_only_prefixed_and_gnubin_programs_get_plain_names() {
    let tmp = tempfile::tempdir().unwrap();
    let mut expected = std::collections::BTreeMap::new();
    for (name, file) in [
        ("sqlite3", "opt/sqlite/bin/sqlite3"), ("nm", "opt/llvm/bin/llvm-nm"),
        ("awk", "bin/gawk"), ("grep", "opt/grep/bin/ggrep"), ("find", "opt/findutils/libexec/gnubin/find"),
        ("tar", "opt/gnu-tar/bin/gtar"), ("bash", "bin/bash"), ("git", "bin/git"),
        ("cat", "opt/coreutils/libexec/gnubin/cat"),
    ] {
        let path = tmp.path().join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(std::env::current_exe().unwrap(), &path).unwrap();
        expected.insert(name.to_owned(), path);
    }
    expected.insert("sh".into(), tmp.path().join("bin/bash"));
    std::os::unix::fs::symlink(std::env::current_exe().unwrap(), tmp.path().join("bin/gtime")).unwrap();
    assert_eq!(cjin_execution::homebrew::links(tmp.path()).collect::<std::collections::BTreeMap<_, _>>(), expected);
}
