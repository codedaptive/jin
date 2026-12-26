// codechi:test zit
#[cfg(unix)]
#[test]
fn dropped_run_folder_reports_failed_removal() {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().unwrap();
    let parent = dir.path().join("parent");
    let run = cjin_runner::RunFolder::make(&parent, "").unwrap();
    let path = run.path().to_path_buf();
    fs::set_permissions(&parent, fs::Permissions::from_mode(0o500)).unwrap();
    drop(run);
    let lines = cjin_runner::take_removal_lines();
    fs::set_permissions(&parent, fs::Permissions::from_mode(0o700)).unwrap();
    let prefix = format!("could not remove {}: ", path.display());
    let reason = std::io::Error::from_raw_os_error(13).to_string();
    assert!(lines.iter().any(|line| line.starts_with(&prefix) && line.contains(&reason)), "{lines:?}");
    assert!(parent.join(format!("{}.cjin-lock", path.file_name().unwrap().to_string_lossy())).is_file());
}
