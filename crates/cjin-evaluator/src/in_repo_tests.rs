// codechi:test zut
use super::in_repo;
use std::path::{Path, PathBuf};

#[test]
fn absent_changed_bounds_the_repository_by_whole_path_segments() {
    let real = Ok(PathBuf::from("/real/repo"));
    let rows = [("/repo/a", true), ("/real/repo/a", true), ("/repo-other/a", false), ("/real/repo-other/a", false), ("/", false)];
    for (path, inside) in rows {
        assert_eq!(in_repo(Path::new(path), Path::new("/repo"), &real), inside, "{path}");
    }
}
