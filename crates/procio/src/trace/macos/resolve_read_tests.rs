use std::path::Path;

use crate::trace::macos::resolve_read::resolve_read;

#[test]
fn resolve_read_joins_a_relative_path_to_its_base() {
    for (name, base, path, expected) in [
        ("empty base takes absolute path", "", "/jin-fixture/hosts", "/jin-fixture/hosts"),
        ("relative path under the base", "/w", "a.txt", "/w/a.txt"),
        ("missing suffix with dots", "/w", "./a/./b", "/w/./a/./b"),
        ("missing suffix with separators", "/w/", "x//y", "/w/x//y"),
        ("parent steps are kept", "/w/sub", "../a", "/w/sub/../a"),
        ("an absolute path ignores the base", "/w", "/abs/f", "/abs/f"),
    ] {
        let (actual, unresolved) = resolve_read(Path::new(base), Path::new(path)).unwrap();
        assert!(!unresolved, "{name}");
        assert_eq!(actual.as_os_str(), expected, "{name}");
    }
}

#[test]
fn unknown_base_read_is_kept_apart_from_report_damage() {
    for (name, bytes) in [
        ("relative read", &b"R\0./a.txt\0"[..]),
        ("relative named read", &b"Bthread\0\0a.txt\0"[..]),
    ] {
        assert!(resolve_read(Path::new(""), Path::new("./a.txt")).is_err(), "{name}");
        let (records, complete, unknown_base) = crate::trace::macos::parse_report::parse_report(bytes, false);
        assert_eq!((complete, unknown_base), (true, true), "{name}");
        assert!(records.is_empty(), "{name}: {records:?}");
    }
}

#[test]
fn resolve_read_keys_paths_through_existing_ancestors() {
    use read_regular::PathKind;
    let root = plain_path::canonical(&std::env::temp_dir(), |e| PathKind::from(e) == PathKind::Absent)
        .unwrap().join(format!("procio-read-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    std::fs::create_dir_all(root.join("real/inner")).unwrap();
    std::os::unix::fs::symlink("real/inner", root.join("link")).unwrap();
    std::fs::write(root.join("real/target"), b"x").unwrap();
    std::os::unix::fs::symlink("target", root.join("real/final-link")).unwrap();
    let cases = [
        ("link/../target", "real/target"),
        ("link/../final-link", "real/final-link"),
        ("link/", "real/inner"),
        ("link/.", "real/inner"),
        ("link/..", "real"),
        ("link/gone/../target", "real/inner/gone/../target"),
    ];
    let results = cases.map(|(path, expected)| {
        let actual = resolve_read(&root, Path::new(path)).unwrap();
        (path, actual, root.join(expected))
    });
    let absolute = resolve_read(Path::new(""), &root.join("link/../target")).unwrap();
    std::os::unix::fs::symlink("loop", root.join("loop")).unwrap();
    let unreadable = resolve_read(&root, Path::new("loop/child"));
    std::fs::remove_dir_all(&root).unwrap();
    assert!(unreadable.is_ok(), "unresolved read must be kept: {unreadable:?}");
    assert_eq!(unreadable.unwrap(), (root.join("loop/child"), true));
    let failed = results.into_iter().filter(|(_, (actual, unresolved), expected)| {
        *unresolved || actual.as_os_str() != expected.as_os_str()
    }).collect::<Vec<_>>();
    assert!(failed.is_empty(), "failed rows (path, actual, expected): {failed:#?}");
    assert!(!absolute.1);
    assert_eq!(absolute.0.as_os_str(), root.join("real/target").as_os_str());
}
