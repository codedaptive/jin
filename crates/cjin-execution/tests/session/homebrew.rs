// codechi:test rit
use super::*;

#[test]
fn absent_copies_name_their_formula_in_the_refusal() {
    let tmp = tempfile::tempdir().unwrap();
    assert_eq!(cjin_execution::homebrew::links(tmp.path()).count(), 0);
    for (name, package) in [
        ("sqlite3", "sqlite"), ("nm", "llvm"), ("awk", "gawk"), ("grep", "grep"),
        ("find", "findutils"), ("tar", "gnu-tar"), ("sh", "bash"), ("bash", "bash"),
        ("git", "git"), ("cat", "coreutils"), ("env", "coreutils"),
    ] {
        let mut trace = report();
        trace.unseen.push(format!("/usr/bin/{name} (Protected)"));
        let message = pending(run(tmp.path(), trace, &[], Default::default(), |_, _| {}), false, false);
        assert!(message.contains("Homebrew") && message.ends_with(&format!(" {package}.")), "{message}");
    }
}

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

#[test]
fn protected_time_stays_refused_without_a_gnu_alternative() {
    let tmp = tempfile::tempdir().unwrap();
    let mut trace = report();
    trace.unseen.push("/usr/bin/time (Protected)".into());
    let message = pending(run(tmp.path(), trace, &[], Default::default(), |_, _| {}), false, false);
    assert!(!message.contains("Homebrew"), "{message}");
}
