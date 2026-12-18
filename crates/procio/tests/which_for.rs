// codechi:test zut
use procio::{which_for, Cmd};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let name = format!("procio-which-{}-{}-{}", std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed));
        let path = std::env::temp_dir().join(name);
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[cfg(unix)]
fn write_program(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    fs::write(path, "#!/bin/sh\n").unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

#[cfg(windows)]
fn write_program(path: &Path) {
    fs::write(path, "@echo x\r\n").unwrap();
}

#[test]
fn which_for_cases() {
    #[cfg(unix)]
    let (relative, relative_file, bare_file) = ("./x.sh", "x.sh", "tool");
    #[cfg(windows)]
    let (relative, relative_file, bare_file) = ("sub\\x.cmd", "sub\\x.cmd", "tool.cmd");

    for (label, program, file, expected) in [
        ("separator under cwd", relative, Some(relative_file), Some("x")),
        ("bare name on command PATH", "tool", Some(bare_file), Some("tool")),
        ("missing", "absent", None, None),
    ] {
        let dir = TempDir::new();
        if let Some(file) = file {
            let path = dir.0.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            write_program(&path);
        }
        let cmd = Cmd {
            cwd: Some(dir.0.clone()),
            env: vec![("PATH".into(), dir.0.clone().into_os_string()),
                      ("PATHEXT".into(), ".CMD".into())],
            ..Cmd::new(program)
        };
        let actual = which_for(&cmd);
        if let Some(expected) = expected {
            let path = actual.unwrap_or_else(|| panic!("{label}: program not found"));
            assert!(path.exists(), "{label}: {path:?} does not exist");
            let name = path.file_name().unwrap().to_str().unwrap();
            #[cfg(unix)]
            assert_eq!(name, if expected == "x" { "x.sh" } else { "tool" }, "{label}");
            #[cfg(windows)]
            assert!(name.eq_ignore_ascii_case(if expected == "x" { "x.cmd" } else { "tool.cmd" }),
                "{label}: unexpected file name {name}");
        } else {
            assert_eq!(actual, None, "{label}");
        }
    }
}
