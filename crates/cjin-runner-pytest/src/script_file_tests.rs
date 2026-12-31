use super::script_file::script_file;

#[test]
fn script_file_preserves_the_command_search_path_and_script() {
    let dir = std::env::temp_dir().join(format!("cjin-pytest-script-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("listing.script");
    script_file(&path, "x = 1\nprint(x)\n").unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(dir).unwrap();
    assert_eq!(text, "import sys\nif not getattr(sys.flags, \"safe_path\", False):\n    sys.path[0] = \"\"\nx = 1\nprint(x)\n");
}
