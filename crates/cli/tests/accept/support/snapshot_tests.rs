use super::{snapshot, write_file, World};

#[test]
fn picks_up_nested_files_and_skips_top_level_git_and_target() {
    let w = World::new();
    let dir = w.root.join("r");
    write_file(&dir, "a.txt", "A");
    write_file(&dir, ".tensile/logs/x.log", "LOG");
    write_file(&dir, "target/debug/out", "built");
    write_file(&dir, ".git/HEAD", "ref");
    write_file(&dir, "src/target/kept.rs", "kept");

    let snap = snapshot(&dir);
    let paths: Vec<&str> = snap.keys().map(String::as_str).collect();
    assert_eq!(paths, [".tensile/logs/x.log", "a.txt", "src/target/kept.rs"]);
    assert_eq!(snap[".tensile/logs/x.log"], b"LOG");
}

#[test]
fn a_missing_folder_is_empty() {
    let w = World::new();
    assert!(snapshot(&w.root.join("none")).is_empty());
}
