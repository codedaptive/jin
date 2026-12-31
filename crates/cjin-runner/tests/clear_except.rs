// codechi:test zit
use cjin_runner::{clear_except, FILLING};
use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;

#[test]
fn clear_except_clears_unkept_entries_and_marker() {
    for (row, keep, marked, error) in [
        ("lock survives", vec![".cjin-lock"], true, None),
        ("several names survive", vec![".cjin-lock", "first", "second"], true, None),
        ("missing marker", vec![".cjin-lock"], false, Some(ErrorKind::NotFound)),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path();
        for name in &keep {
            fs::write(path.join(name), "kept").unwrap();
        }
        fs::write(path.join("stray"), "discard").unwrap();
        fs::create_dir(path.join("stray-dir")).unwrap();
        fs::write(path.join("stray-dir/inside"), "discard").unwrap();
        if marked {
            fs::write(path.join(FILLING), "").unwrap();
        }

        let result = clear_except(path, &keep);
        assert_eq!(result.err().map(|e| e.kind()), error, "{row}");
        let remaining: BTreeSet<_> = fs::read_dir(path)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        let expected: BTreeSet<_> = keep.iter().map(|name| name.to_string()).collect();
        assert_eq!(remaining, expected, "{row}");
    }
}

#[cfg(target_os = "macos")]
#[test]
fn clear_except_reports_failed_removals_and_continues() {
    use std::{io, process::Command};

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path();
    fs::create_dir(path.join("stray-dir")).unwrap();
    for name in ["stray-dir/inside", "stray-file", "other"] {
        fs::write(path.join(name), "discard").unwrap();
    }
    fs::write(path.join(".cjin-lock"), "kept").unwrap();
    fs::write(path.join(FILLING), "").unwrap();
    for name in ["stray-dir/inside", "stray-file"] {
        assert!(Command::new("/usr/bin/chflags").arg("uchg").arg(path.join(name)).status().unwrap().success());
    }

    let result = clear_except(path, &[".cjin-lock"]);
    let other_exists = path.join("other").exists();
    let marker_exists = path.join(FILLING).exists();
    let kept_exists = path.join(".cjin-lock").exists();
    let lines = cjin_runner::take_removal_lines();
    for name in ["stray-dir/inside", "stray-file"] {
        assert!(Command::new("/usr/bin/chflags").arg("nouchg").arg(path.join(name)).status().unwrap().success());
    }

    assert!(result.is_ok(), "{result:?}");
    assert!(!other_exists);
    assert!(marker_exists, "the half-made folder lost its filling marker");
    assert!(kept_exists);
    for name in ["stray-dir", "stray-file"] {
        let prefix = format!("could not remove {}: ", path.join(name).display());
        let reason = io::Error::from_raw_os_error(1).to_string();
        assert!(lines.iter().any(|line| line.starts_with(&prefix) && line.contains(&reason)), "{name}: {lines:?}");
    }
}
