pub fn repository(levels: &[String]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    assert!(scratch_procs::git(dir.path())
        .args(["init", "-q", "-b", "main"]).status().unwrap().success());
    assert!(scratch_procs::git(dir.path())
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "commit", "--allow-empty", "-qm", "initial"])
        .status().unwrap().success());
    let values = levels.iter().map(|word| format!("\"{word}\"")).collect::<Vec<_>>().join(", ");
    std::fs::write(dir.path().join("jin.toml"), format!("levels = [{values}]\n")).unwrap();
    dir
}
