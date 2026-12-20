use super::watch::Watch::{Arguments, Traced};
use super::watch_decision::watch_decision;
use std::ffi::OsStr;
use std::path::Path;

#[test]
fn selects_watch_for_each_program() {
    let built = Some(OsStr::new("/target"));
    for (program, unseen, protected, star, roots, created, expected) in [
        ("/tools/rustdoc", true, true, true, built, None, Traced),
        ("/tools/rustc", true, true, true, built, None, Traced),
        ("/tmp/doc/test", false, false, true, built, Some("/tmp/doc"), Traced),
        ("/tmp/doc/test", false, false, true, built, Some("/tmp/do"), Arguments),
        ("/bin/tool", false, true, true, built, None, Arguments),
        ("/tools/link", false, false, false, None, None, Traced),
        ("/tools/swiftc", false, true, true, None, None, Traced),
        ("/tools/swiftc", false, false, true, built, None, Arguments),
    ] {
        let path = Path::new(program);
        let actual = watch_decision(
            path.file_name().and_then(OsStr::to_str),
            Some(path),
            unseen,
            protected,
            star,
            roots,
            created.into_iter().map(Path::new),
        );
        assert!(actual == expected, "{program}, built={roots:?}, created={created:?}");
    }
}
