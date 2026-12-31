// codechi:test zit
#[cfg(unix)]
#[test]
fn trace_removes_read_only_scratch_tmpdir() {
    use cjin_tracer::Tracer;
    use std::ffi::OsStr;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;
    use std::time::Duration;

    let dir = tempfile::tempdir().unwrap();
    let result = cjin_tracer_procio::Procio.trace(
        OsStr::new("/bin/sh"),
        &["-c".into(), "printf '%s\\n' \"$TMPDIR\"; printf data > \"$TMPDIR/file\"; /bin/chmod 500 \"$TMPDIR\"".into()],
        dir.path(), &[], &[], Duration::from_secs(30), None,
    );
    let scratch = PathBuf::from(result.output.trim());
    let identified = result.created.contains(&scratch);
    let removed = identified && !scratch.exists();
    if identified && !removed {
        std::fs::set_permissions(&scratch, std::fs::Permissions::from_mode(0o700)).unwrap();
        std::fs::remove_dir_all(&scratch).unwrap();
    }
    assert_eq!(result.code, Some(0), "{} {}", result.why, result.output);
    assert!(identified, "{:?}", result.created);
    assert!(removed, "scratch folder remains: {}", scratch.display());
    let fields: Vec<_> = scratch.file_name().unwrap().to_str().unwrap().strip_prefix("cj-").unwrap().split('-').collect();
    assert_eq!(fields.len(), 3, "{}", scratch.display());
    assert_eq!(fields[0], std::process::id().to_string());
    assert_eq!(fields[1], procio::own_start().to_string());
}
