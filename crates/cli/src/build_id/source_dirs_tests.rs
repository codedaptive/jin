use super::source_dirs;
use crate::integration::scratch_repo::Scratch;

#[test]
fn source_dirs_lists_each_crates_src_folder() {
    let folder = Scratch::new();
    // Two crates with src, a crate with no src, and a src outside crates/: only a's and b's src, in any order.
    for path in ["crates/b/src/lib.rs", "crates/a/src/lib.rs", "crates/c/lib.rs", "tools/src/main.rs"] {
        folder.write(path, "x\n");
    }
    let mut dirs = source_dirs(&folder.0);
    dirs.sort();
    assert_eq!(dirs, [folder.0.join("crates/a/src"), folder.0.join("crates/b/src")]);
}
