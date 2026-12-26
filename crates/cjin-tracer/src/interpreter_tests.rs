// codechi:test zut
use std::path::Path;

#[test]
fn names_only_interpreters_the_repository_does_not_build() {
    let mut failed = Vec::new();
    for (image, expected) in [
        ("/opt/bin/python", true),
        ("/usr/bin/python3", true),
        ("/opt/bin/python3.12", true),
        ("/opt/bin/python3.13t", true),
        ("/opt/bin/python3t", true),
        ("/opt/bin/python3.12d", true),
        ("/opt/bin/python3.7dm", true),
        ("/opt/Python.framework/Versions/3.15/Resources/Python.app/Contents/MacOS/Python", true),
        ("/opt/bin/python.exe", true),
        ("/opt/bin/node", true),
        ("/opt/bin/ruby", true),
        ("/opt/bin/perl", true),
        ("/opt/bin/php", true),
        ("/bin/sh", true),
        ("/bin/bash", true),
        ("/bin/zsh", true),
        ("/bin/dash", true),
        ("/repo/.venv/bin/python3", true),
        ("/target/bin/python3", true),
        ("/opt/bin/python3-config", false),
        ("/opt/bin/nodejs", false),
        ("/bin/cp", false),
        ("/opt/bin/pythonista", false),
        ("/opt/bin/python3.x", false),
        ("/repo/target/debug/bash", false),
        ("/repo/sub/.build/debug/node", false),
        ("/build/work/ruby", false),
    ] {
        if crate::interpreter(Path::new(image), Path::new("/repo"), &[Path::new("/build")]) != expected {
            failed.push(image);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
