use super::not_checked_out_paths::not_checked_out_paths;
use crate::integration::scratch_repo::Scratch;

#[test]
fn not_checked_out_paths_lists_skip_worktree_and_missing_paths() {
    let repo = Scratch::repo();
    for path in ["in/a.rs", "out/a.rs", "d.rs"] {
        repo.write(path, "content\n");
    }
    // each git step, in order: commit all, then narrow the cone to in/ (files at the top stay checked out).
    let steps: [&[&str]; 3] = [
        &["add", "-A"],
        &["-c", "user.name=zit", "-c", "user.email=zit@example.invalid", "commit", "-q", "-m", "fixture"],
        &["sparse-checkout", "set", "in"],
    ];
    for args in steps {
        let output = repo.git(args);
        assert_eq!(output.code, Some(0), "{args:?} {output:?}");
    }
    // d.rs, tracked and deleted from the disk, is missing; out/a.rs is skip-worktree; in/a.rs is checked out.
    std::fs::remove_file(repo.0.join("d.rs")).unwrap();
    assert_eq!(not_checked_out_paths(&repo.0).unwrap(), ["d.rs", "out/a.rs"]);
}
