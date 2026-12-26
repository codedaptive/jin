// codechi:test zit
use super::config_text;
use cjin_cases::ToolFault;

#[test]
fn reads_regular_config_or_reports_bad_config() {
    let dir = tempfile::tempdir().unwrap();
    for (name, kind) in [
        ("regular", "regular"),
        ("missing", "missing"),
        ("directory", "directory"),
        #[cfg(unix)]
        ("fifo", "fifo"),
        ("non_utf8", "non_utf8"),
        #[cfg(unix)]
        ("mode000", "mode000"),
    ] {
        let path = dir.path().join(name);
        match kind {
            "regular" => std::fs::write(&path, "levels = []\n").unwrap(),
            "directory" => std::fs::create_dir(&path).unwrap(),
            "non_utf8" => std::fs::write(&path, [0xff]).unwrap(),
            #[cfg(unix)]
            "mode000" => {
                use std::os::unix::fs::PermissionsExt;
                std::fs::write(&path, "levels = []\n").unwrap();
                std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).unwrap();
                if std::fs::File::open(&path).is_ok() {
                    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
                    eprintln!("{name}: skipped: mode 000 does not stop this process reading (root)");
                    continue;
                }
            }
            #[cfg(unix)]
            "fifo" => {
                use std::os::unix::ffi::OsStrExt;
                let name = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
                // SAFETY: name is a valid NUL-terminated pathname and the mode is valid.
                assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
            }
            _ => {}
        }
        let result = config_text(&path);
        #[cfg(unix)]
        if kind == "mode000" {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
        }
        match kind {
            "regular" => assert_eq!(result.unwrap(), Some("levels = []\n".into()), "{name}"),
            "missing" => assert_eq!(result.unwrap(), None, "{name}"),
            _ => {
                let error = result.unwrap_err();
                assert!(error.starts_with("4:"), "{name}: {error}");
                assert_eq!(ToolFault::from_text(&error).unwrap().reason, "bad-config", "{name}: {error}");
                assert!(error.contains(path.to_str().unwrap()), "{name}: {error}");
                if kind == "directory" || kind == "fifo" || kind == "mode000" {
                    assert!(error.contains("unreadable"), "{name}: {error}");
                }
            }
        }
    }
}
