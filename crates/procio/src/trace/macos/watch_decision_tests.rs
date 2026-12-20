use super::watch::Watch::{Arguments, Traced};
use super::watch_decision::watch_decision;
use std::ffi::OsStr;
use std::path::Path;

#[test]
fn selects_watch_for_each_program() {
    let built = Some(OsStr::new("/target"));
    for (program, unseen, protected, star, roots, expected) in [
        ("/tools/rustdoc", true, true, true, built, Traced),
        ("/tools/rustc", true, true, true, built, Traced),
        ("/target/doc/test", false, false, true, built, Traced),
        ("/tmp/doc/test", false, false, true, built, Arguments),
        ("/tools/python3", false, false, true, built, Arguments),
        ("/tmp/doc/test", true, false, true, built, Arguments),
        ("/bin/tool", false, true, true, built, Arguments),
        ("/tools/link", false, false, false, None, Traced),
        ("/tools/swiftc", false, true, true, None, Traced),
        ("/tools/swiftc", false, false, true, built, Arguments),
    ] {
        let path = Path::new(program);
        let actual = watch_decision(
            path.file_name().and_then(OsStr::to_str),
            Some(path),
            unseen,
            protected,
            star,
            roots,
        );
        assert!(actual == expected, "{program}, built={roots:?}, unseen={unseen}");
    }
}
