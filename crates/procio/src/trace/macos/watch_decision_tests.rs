use super::watch::Watch::{Arguments, Traced};
use super::watch_decision::watch_decision;
use std::ffi::OsStr;
use std::path::Path;

#[test]
fn selects_watch_for_each_program() {
    let built = Some(OsStr::new("/target"));
    let launcher = Some(Path::new("/opt/py/bin/python3.15"));
    let python = "/py/Python.app/Contents/MacOS/Python";
    for (program, unseen, protected, star, roots, root, nested, expected) in [
        ("/tools/rustdoc", true, true, true, built, None, false, Traced),
        ("/tools/rustc", true, true, true, built, None, false, Traced),
        ("/target/doc/test", false, false, true, built, None, false, Traced),
        ("/tmp/doc/test", false, false, true, built, None, false, Arguments),
        ("/tools/python3", false, false, true, built, None, false, Arguments),
        ("/tmp/doc/test", true, false, true, built, None, false, Arguments),
        ("/bin/tool", false, true, true, built, None, false, Arguments),
        ("/tools/link", false, false, false, None, None, false, Traced),
        ("/tools/swiftc", false, true, true, None, None, false, Traced),
        ("/tools/swiftc", false, false, true, built, None, false, Arguments),
        (python, false, false, true, built, launcher, false, Traced),
        (python, false, false, true, built, None, false, Arguments),
        ("/tmp/tool", false, false, true, built, Some(Path::new("/target/debug/deps/t-1")), false, Arguments),
        ("/bin/tool", false, true, true, built, launcher, false, Arguments),
        ("/tools/python3", false, false, true, None, launcher, false, Traced),
        ("/tmp/runner/root", false, false, true, built, None, true, Traced),
        ("/bin/tool", false, true, true, built, None, true, Arguments),
        ("/tmp/runner/root", false, false, true, built, None, false, Arguments),
    ] {
        let path = Path::new(program);
        let actual = watch_decision(
            path.file_name().and_then(OsStr::to_str),
            Some(path),
            unseen,
            protected,
            star,
            roots,
            root,
            nested,
        );
        assert!(actual == expected, "{program}, built={roots:?}, root={root:?}, nested={nested}, unseen={unseen}");
    }
}
