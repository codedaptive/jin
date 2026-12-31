use super::canonical;
use crate::scratch::{absent, Scratch};
use std::path::Path;

#[test]
fn keeps_the_missing_parts_as_given() {
    let scratch = Scratch::new("canonical-missing");
    for suffix in ["gone", "gone/deeper", "gone/", "gone/.", "gone//deeper"] {
        let named = scratch.named(suffix);
        let found = canonical(Path::new(&named), absent).unwrap();
        assert_eq!(found.as_os_str(), named, "{suffix}");
    }
}

#[test]
fn a_relative_name_is_resolved_from_the_current_folder() {
    let here = crate::plain(&std::env::current_dir().unwrap().canonicalize().unwrap());
    let found = canonical(Path::new("jin-plain-path-gone"), absent).unwrap();
    assert_eq!(
        found.as_os_str(),
        here.join("jin-plain-path-gone").as_os_str()
    );
    assert_eq!(canonical(Path::new(""), absent).unwrap().as_os_str(), "");
}

#[test]
fn an_error_not_called_missing_is_returned() {
    let scratch = Scratch::new("canonical-refused");
    let error = canonical(&scratch.root().join("gone"), |_| false).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
}

#[cfg(unix)]
#[test]
fn resolves_what_exists_through_the_file_system() {
    let scratch = Scratch::linked("canonical-links");
    let rows = [
        ("link/file", "dir/file"),
        ("link/", "dir"),
        ("link/.", "dir"),
        ("deep/..", "dir"),
        ("link/gone/deeper", "dir/gone/deeper"),
        ("link/gone/./deeper", "dir/gone/./deeper"),
        ("link/gone/../file", "dir/gone/../file"),
        ("dir/file/under", "dir/file/under"),
        ("dangling", "dangling"),
    ];
    for (suffix, wanted) in rows {
        let found = canonical(Path::new(&scratch.named(suffix)), absent).unwrap();
        assert_eq!(found.as_os_str(), scratch.named(wanted), "{suffix}");
    }
    for suffix in ["loop", "loop/under"] {
        assert!(
            canonical(Path::new(&scratch.named(suffix)), absent).is_err(),
            "{suffix}"
        );
    }
}

#[cfg(unix)]
#[test]
fn keeps_missing_bytes_that_are_not_utf8() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let scratch = Scratch::new("canonical-bytes");
    let named = scratch.root().join(OsStr::from_bytes(b"a\xff/under"));
    let found = canonical(&named, |_| true).unwrap();
    assert_eq!(found.as_os_str(), named.as_os_str());
}

#[cfg(windows)]
#[test]
fn a_verbatim_drive_name_is_given_in_drive_form() {
    let scratch = Scratch::new("canonical-verbatim");
    for suffix in ["gone", r"gone\"] {
        let mut named = std::ffi::OsString::from(r"\\?\");
        named.push(scratch.named(suffix));
        let found = canonical(Path::new(&named), absent).unwrap();
        assert_eq!(found.as_os_str(), scratch.named(suffix), "{suffix}");
    }
}
