use std::path::Path;

use crate::trace::linux::resolve_traced_path::resolve_traced_path;

#[test]
fn resolve_traced_path_makes_the_named_path_absolute() {
    let cases = [
        ("absolute kept", "/jin-fixture/hosts", Some("/work"), false, Some("/jin-fixture/hosts")),
        ("absolute with no base", "/jin-fixture/hosts", None, false, Some("/jin-fixture/hosts")),
        ("missing suffix with separators", "/a//./b/", None, false, Some("/a//./b/")),
        ("dot-dot kept", "/a/../b", None, false, Some("/a/../b")),
        ("relative joined", "src/main.rs", Some("/work"), false, Some("/work/src/main.rs")),
        ("relative dot joined", "./a", Some("/work"), false, Some("/work/./a")),
        ("relative dot-dot kept", "../a", Some("/work/x"), false, Some("/work/x/../a")),
        ("empty is the base", "", Some("/work/dir"), true, Some("/work/dir")),
        ("empty without the flag", "", Some("/work"), false, None),
        ("empty with a base with no root", "", Some("pipe:[7]"), true, None),
    ];
    for (name, path, base, empty_is_base, expected) in cases {
        let actual = resolve_traced_path(Path::new(path), base.map(Path::new), empty_is_base).unwrap();
        assert_eq!(actual.as_deref().map(Path::as_os_str), expected.map(std::ffi::OsStr::new), "{name}");
    }
}

#[test]
fn resolve_traced_path_unknown_folder_is_a_lost_read() {
    for (name, base, lost) in [
        ("unknown cwd", None, true),
        ("non-folder fd", Some("socket:[123]"), false),
        ("pipe fd", Some("pipe:[7]"), false),
    ] {
        let result = resolve_traced_path(Path::new("a"), base.map(Path::new), false);
        if lost {
            assert!(result.is_err(), "{name}: {result:?}");
        } else {
            assert!(matches!(result, Ok(None)), "{name}: {result:?}");
        }
    }
}

#[cfg(unix)]
#[test]
fn resolve_traced_path_keys_paths_through_existing_ancestors() {
    use read_regular::PathKind;
    let root = plain_path::canonical(&std::env::temp_dir(), |e| PathKind::from(e) == PathKind::Absent)
        .unwrap().join(format!("procio-traced-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    std::fs::create_dir_all(root.join("real/inner")).unwrap();
    std::os::unix::fs::symlink("real/inner", root.join("link")).unwrap();
    std::fs::write(root.join("real/target"), b"x").unwrap();
    let cases = [
        ("link/../target", "real/target"),
        ("link", "link"),
        ("link/", "real/inner"),
        ("link/.", "real/inner"),
        ("link/..", "real"),
        ("link/gone//./../file", "real/inner/gone//./../file"),
    ];
    let results = cases.map(|(path, expected)| {
        let actual = resolve_traced_path(Path::new(path), Some(&root), false).unwrap();
        (path, actual, root.join(expected))
    });
    std::os::unix::fs::symlink("loop", root.join("loop")).unwrap();
    let unreadable = resolve_traced_path(Path::new("loop/child"), Some(&root), false);
    std::fs::remove_dir_all(root).unwrap();
    assert!(unreadable.is_err(), "a link loop is not a missing parent");
    let failed = results.into_iter().filter(|(_, actual, expected)| {
        actual.as_deref().map(Path::as_os_str) != Some(expected.as_os_str())
    }).collect::<Vec<_>>();
    assert!(failed.is_empty(), "failed rows (path, actual, expected): {failed:#?}");
}
