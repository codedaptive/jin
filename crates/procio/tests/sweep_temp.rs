// codechi:test zit
use std::fs;
use std::process::{Command, Stdio};

#[test]
fn sweep_temp() {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .arg("--list").stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    let dead = child.id();
    child.wait().unwrap();
    let live = std::process::id();
    let start = procio::own_start();
    for (prefix, fields) in [("jin-home-", 4), ("jin-trace-", 4), ("cj-", 3)] {
        let parent = std::env::temp_dir().join(format!("procio-sweep-temp-{live}-{prefix}"));
        fs::create_dir(&parent).unwrap();
        let suffix = if fields == 4 { "-2-3" } else { "-2" };
        let rows = [
            ("dead", format!("{prefix}{dead}-{start}{suffix}"), false, false),
            ("live", format!("{prefix}{live}-{start}{suffix}"), true, false),
            ("reused pid", format!("{prefix}{live}-{}{suffix}", start - 10_000_000_000), false, false),
            ("notes", "jin-home-notes".into(), true, false),
            ("too few fields", format!("{prefix}{dead}-{start}"), true, false),
            ("foreign prefix", format!("other-{dead}-1-2-3"), true, false),
            ("file", format!("{prefix}{dead}-1{}", if fields == 4 { "-4-5" } else { "-4" }), true, true),
        ];
        for (_, name, _, file) in &rows {
            let path = parent.join(name);
            if *file { fs::write(path, b"x").unwrap(); } else { fs::create_dir(path).unwrap(); }
        }
        procio::sweep_temp(&parent, prefix, fields);
        for (row, name, kept, _) in rows {
            assert_eq!(parent.join(name).exists(), kept, "{prefix}: {row}");
        }
        fs::remove_dir_all(parent).unwrap();
    }
}

#[cfg(unix)]
#[test]
fn sweep_temp_reports_failed_removal() {
    use std::os::unix::fs::PermissionsExt;
    let mut child = Command::new(std::env::current_exe().unwrap())
        .arg("--list").stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    let dead = child.id();
    child.wait().unwrap();
    for (prefix, fields) in [("jin-home-", 4), ("jin-trace-", 4), ("cj-", 3)] {
        let parent = std::env::temp_dir().join(format!("procio-sweep-denied-{}-{prefix}", std::process::id()));
        fs::create_dir(&parent).unwrap();
        let path = parent.join(format!("{prefix}{dead}-1-2{}", if fields == 4 { "-3" } else { "" }));
        fs::create_dir(&path).unwrap();
        fs::set_permissions(&parent, fs::Permissions::from_mode(0o500)).unwrap();
        procio::sweep_temp(&parent, prefix, fields);
        fs::set_permissions(&parent, fs::Permissions::from_mode(0o700)).unwrap();
        let lines: Vec<_> = procio::take_removals().into_iter().filter(|line| line.contains(&path.to_string_lossy().to_string())).collect();
        assert!(path.exists(), "{prefix}: denied folder");
        assert_eq!(lines.len(), 1, "{prefix}: {lines:?}");
        assert!(lines[0].starts_with(&format!("could not remove {}: ", path.display())), "{prefix}: {lines:?}");
        fs::remove_dir_all(parent).unwrap();
    }
}
