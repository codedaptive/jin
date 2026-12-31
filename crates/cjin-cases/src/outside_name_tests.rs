// codechi:test zut
#[cfg(unix)]
#[test]
fn outside_name() {
    use crate::ToolFault;
    use std::ffi::OsStr;
    use std::path::{Path, PathBuf};

    let top = Path::new("/top");
    for (label, home, entry, expected) in [
        ("home file", Some("/h"), "~/x", "/h/x"),
        ("parent under home", Some("/h"), "~/a/../b", "/h/b"),
        ("home itself", Some("/h"), "~/", "/h"),
        ("root home", Some("/"), "~/x", "/x"),
        ("parent of top", None, "../x", "/x"),
        ("current folder", None, "./x", "/top/x"),
        ("absolute", None, "/abs", "/abs"),
        ("relative", None, "ext/f", "/top/ext/f"),
        ("parent under top", None, "a/../b", "/top/b"),
        ("bare tilde", None, "~", "/top/~"),
    ] {
        assert_eq!(crate::outside_name(top, home.map(OsStr::new), entry), Ok(PathBuf::from(expected)), "{label}");
    }
    for (label, home) in [
        ("missing home", None),
        ("empty home", Some("")),
        ("relative home", Some("rel/h")),
    ] {
        let result = crate::outside_name(top, home.map(OsStr::new), "~/x");
        assert_eq!(result, Err(ToolFault::no_home("~/x")), "{label}");
        assert!(result.is_err_and(|(_, cause)| cause.contains("~/x")), "{label}");
    }
}
