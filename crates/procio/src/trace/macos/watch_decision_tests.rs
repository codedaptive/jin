use super::watch::Watch::{Arguments, Traced};
use super::watch_decision::watch_decision;
use std::ffi::OsStr;
use std::path::Path;

#[test]
fn selects_watch_for_each_program() {
    let built = Some(OsStr::new("/target"));
    for (program, unseen, protected, star, roots, created, overflowed, expected) in [
        ("/tools/rustdoc", true, true, true, built, None, false, Traced),
        ("/tools/rustc", true, true, true, built, None, false, Traced),
        ("/tmp/doc/test", false, false, true, built, Some("/tmp/doc"), false, Traced),
        ("/tmp/doc/test", false, false, true, built, Some("/tmp/do"), false, Arguments),
        ("/tmp/doc/test", false, false, true, built, Some("/tmp/do"), true, Traced),
        ("/tmp/doc/test", true, false, true, built, Some("/tmp/do"), true, Arguments),
        ("/bin/tool", false, true, true, built, None, false, Arguments),
        ("/tools/link", false, false, false, None, None, false, Traced),
        ("/tools/swiftc", false, true, true, None, None, false, Traced),
        ("/tools/swiftc", false, false, true, built, None, false, Arguments),
    ] {
        let path = Path::new(program);
        let actual = watch_decision(
            path.file_name().and_then(OsStr::to_str),
            Some(path),
            unseen,
            protected,
            star,
            roots,
            (created.into_iter().map(Path::new), overflowed),
        );
        assert!(actual == expected, "{program}, built={roots:?}, created={created:?}, overflowed={overflowed}, unseen={unseen}");
    }
}
