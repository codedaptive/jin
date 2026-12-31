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
        let actual = actual.map(|(path, unresolved)| (path.into_os_string(), unresolved));
        assert_eq!(actual, expected.map(|path| (std::ffi::OsString::from(path), false)), "{name}");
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

#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
#[test]
fn unresolved_creating_open_remains_a_write() {
    use crate::trace::linux::{arch::Arch, read_kind_of::read_kind_of, syscall_regs::SyscallRegs};
    let root = std::env::temp_dir().join(format!("procio-create-loop-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    std::os::unix::fs::symlink("loop", root.join("loop")).unwrap();
    for (arch, nr) in [(Arch::X86_64, 257), (Arch::Aarch64, 56)] {
        let regs = SyscallRegs { nr, args: [0, 0, 0o101, 0, 0, 0] };
        assert_eq!(read_kind_of(0, arch, &regs, &root.join("loop/child")), Ok(crate::ReadKind::Write));
    }
    std::fs::remove_dir_all(root).unwrap();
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
    std::fs::remove_dir_all(&root).unwrap();
    assert!(unreadable.is_ok(), "unresolved read must be kept: {unreadable:?}");
    assert_eq!(unreadable.unwrap(), Some((root.join("loop/child"), true)));
    let failed = results.into_iter().filter(|(_, actual, expected)| {
        actual.as_ref().map(|(path, unresolved)| (path.as_os_str(), *unresolved)) != Some((expected.as_os_str(), false))
    }).collect::<Vec<_>>();
    assert!(failed.is_empty(), "failed rows (path, actual, expected): {failed:#?}");
}
