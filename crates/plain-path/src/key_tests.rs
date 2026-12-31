use super::key;
use crate::scratch::{absent, Scratch};
use std::path::Path;

#[test]
fn keeps_missing_parts_and_the_final_separator_or_dot() {
    let scratch = Scratch::new("key-missing");
    for suffix in ["gone", "gone/deeper", "gone/./deeper", "gone/", "gone/."] {
        let named = scratch.named(suffix);
        let found = key(Path::new(&named), absent).unwrap();
        assert_eq!(found.as_os_str(), named, "{suffix}");
    }
}

#[test]
fn a_relative_name_is_keyed_from_the_current_folder() {
    let here = crate::plain(&std::env::current_dir().unwrap().canonicalize().unwrap());
    let found = key(Path::new("jin-plain-path-gone"), absent).unwrap();
    assert_eq!(
        found.as_os_str(),
        here.join("jin-plain-path-gone").as_os_str()
    );
    assert_eq!(key(Path::new(""), absent).unwrap().as_os_str(), "");
}

#[cfg(unix)]
#[test]
fn keys_a_final_link_as_itself_and_resolves_through_what_is_not_a_name() {
    let scratch = Scratch::linked("key-links");
    let rows = [
        ("link", "link"),
        ("dir/flink", "dir/flink"),
        ("dangling", "dangling"),
        ("loop", "loop"),
        ("link/file", "dir/file"),
        ("link/flink", "dir/flink"),
        ("link/", "dir"),
        ("link/.", "dir"),
        ("deep/..", "dir"),
        ("link/gone", "dir/gone"),
        ("link/gone/./deeper", "dir/gone/./deeper"),
        ("link/gone/", "dir/gone/"),
        ("dir/file/under", "dir/file/under"),
    ];
    for (suffix, wanted) in rows {
        let found = key(Path::new(&scratch.named(suffix)), absent).unwrap();
        assert_eq!(found.as_os_str(), scratch.named(wanted), "{suffix}");
    }
    assert!(key(Path::new(&scratch.named("loop/under")), absent).is_err());
}

#[cfg(unix)]
#[test]
fn keeps_a_final_name_that_is_not_utf8() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let scratch = Scratch::new("key-bytes");
    let named = scratch.root().join(OsStr::from_bytes(b"a\xff"));
    assert_eq!(key(&named, absent).unwrap().as_os_str(), named.as_os_str());
}

#[cfg(windows)]
#[test]
fn a_verbatim_drive_name_is_keyed_in_drive_form() {
    let scratch = Scratch::new("key-verbatim");
    let mut named = std::ffi::OsString::from(r"\\?\");
    named.push(scratch.named("gone"));
    let found = key(Path::new(&named), absent).unwrap();
    assert_eq!(found.as_os_str(), scratch.named("gone"));
}
