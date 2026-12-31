// codechi:test zut
use super::repo_folder;
use std::path::Path;

#[test]
fn the_nearest_folder_with_git_else_the_current_one() {
    for (case, cwd, with_git, expected) in [
        ("at the top", "/w/repo", &["/w/repo"][..], "/w/repo"),
        ("inside", "/w/repo/crates/a", &["/w/repo"], "/w/repo"),
        ("nested repositories", "/w/repo/inner/src", &["/w/repo", "/w/repo/inner"], "/w/repo/inner"),
        ("no repository", "/w/plain", &[], "/w/plain"),
    ] {
        let has_git = |folder: &Path| with_git.iter().any(|top| Path::new(top) == folder);
        assert_eq!(repo_folder(Path::new(cwd), &has_git), Path::new(expected), "{case}");
    }
}
