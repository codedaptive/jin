// codechi:test zit
use cjin_runner::{fill_marked, FILLING};
use std::cell::Cell;
use std::fs;

#[test]
fn fill_marked_handles_success_failure_and_unwritable_destination() {
    for (row, exists, fill_result, expected) in [
        ("successful fill", true, true, true),
        ("failed fill", true, false, false),
        ("missing destination", false, false, false),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let into = dir.path().join("copy");
        if exists {
            fs::create_dir(&into).unwrap();
            fs::write(into.join(".cjin-lock"), "lock").unwrap();
        }
        let called = Cell::new(false);
        let result = fill_marked(&into, &[".cjin-lock"], || {
            called.set(true);
            assert!(into.join(FILLING).is_file(), "{row}");
            fs::write(into.join("product"), "contents").unwrap();
            fill_result
        });

        assert_eq!(result.unwrap(), expected, "{row}");
        assert_eq!(called.get(), exists, "{row}");
        assert_eq!(into.join("product").exists(), expected, "{row}");
        assert!(!into.join(FILLING).exists(), "{row}");
        assert_eq!(into.join(".cjin-lock").exists(), exists, "{row}");
    }
}

#[cfg(target_os = "macos")]
#[test]
fn fill_marked_continues_after_failed_fill_cleanup() {
    use std::process::Command;

    let dir = tempfile::tempdir().unwrap();
    let into = dir.path().join("copy");
    fs::create_dir(&into).unwrap();
    fs::write(into.join(".cjin-lock"), "lock").unwrap();
    let protected = into.join("protected");
    let result = fill_marked(&into, &[".cjin-lock"], || {
        fs::write(&protected, "contents").unwrap();
        fs::write(into.join("other"), "contents").unwrap();
        assert!(Command::new("/usr/bin/chflags").arg("uchg").arg(&protected).status().unwrap().success());
        false
    });
    let other_exists = into.join("other").exists();
    let marker_exists = into.join(FILLING).exists();
    let kept_exists = into.join(".cjin-lock").exists();
    assert!(Command::new("/usr/bin/chflags").arg("nouchg").arg(&protected).status().unwrap().success());

    assert!(matches!(result, Ok(false)), "{result:?}");
    assert!(!other_exists);
    assert!(marker_exists, "the half-made folder lost its filling marker");
    assert!(kept_exists);
}
